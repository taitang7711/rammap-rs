#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! RAMMap RS — a native Win32 memory inspector drawn entirely by hand.
//!
//! The shell owns the window frame, hit-testing, timers, tray icon, registry
//! settings, and the dialogs; theme/gfx/view/sections do the drawing.

mod theme;
mod gfx;
mod view;
mod sections;

use gfx::{Hit, R as Gr};
use rammap_core::{collector, config, empty, model::MemorySnapshot, scheduler, win, xml};
use std::cell::Cell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_SETCURSOR: u32 = 0x0020;
const WM_GETMINMAXINFO: u32 = 0x0024;
const WM_NCCALCSIZE: u32 = 0x0083;
const WM_NCHITTEST: u32 = 0x0084;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_PRINTCLIENT: u32 = 0x0318;
const WM_DPICHANGED: u32 = 0x02E0;
const WM_TRAY: u32 = 0x8001;
const WM_APP_EXIT: u32 = 0x8002;
const WM_COMMAND: u32 = 0x0111;

const TRAY_RESTORE: usize = 3001;
const TRAY_REFRESH: usize = 3002;
const TRAY_SETTINGS: usize = 3003;
const TRAY_EXIT: usize = 3004;

const HTCLIENT: isize = 1;
const HTCAPTION: isize = 2;
const HTLEFT: isize = 10;
const HTRIGHT: isize = 11;
const HTTOP: isize = 12;
const HTTOPLEFT: isize = 13;
const HTTOPRIGHT: isize = 14;
const HTBOTTOM: isize = 15;
const HTBOTTOMLEFT: isize = 16;
const HTBOTTOMRIGHT: isize = 17;

const CS_DBLCLKS: u32 = 0x0008;
const CS_DROPSHADOW: u32 = 0x0002_0000;
const WS_POPUP: u32 = 0x8000_0000;
const WS_THICKFRAME: u32 = 0x0004_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_MAXIMIZEBOX: u32 = 0x0001_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_EX_APPWINDOW: u32 = 0x0004_0000;
const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SW_MINIMIZE: i32 = 6;
const SW_RESTORE: i32 = 9;
const SW_MAXIMIZE: i32 = 3;

static START_MIN: AtomicBool = AtomicBool::new(false);

#[repr(C)]
struct WNDCLASSEXW {
    cbSize: u32, style: u32, lpfnWndProc: usize, cbClsExtra: i32, cbWndExtra: i32,
    hInstance: isize, hIcon: isize, hCursor: isize, hBrush: isize,
    lpszMenuName: *const u16, lpszClassName: *const u16, hIconSm: isize,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct POINT { x: i32, y: i32 }
#[repr(C)]
struct RECT { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
struct MSG { hwnd: isize, message: u32, wParam: usize, lParam: isize, time: u32, pt: POINT, lPrivate: u32 }
#[repr(C)]
struct PAINTSTRUCT { hdc: isize, fErase: i32, rcPaint: RECT, fRestore: i32, fIncUpdate: i32, rgbReserved: [u8; 32] }
#[repr(C)]
#[derive(Clone, Copy)]
struct MINMAXINFO { ptReserved: POINT, ptMaxSize: POINT, ptMaxPosition: POINT, ptMinTrackSize: POINT, ptMaxTrackSize: POINT }
#[repr(C)]
struct BITMAPINFOHEADER {
    biSize: u32, biWidth: i32, biHeight: i32, biPlanes: u16, biBitCount: u16,
    biCompression: u32, biSizeImage: u32, biXPelsPerMeter: i32, biYPelsPerMeter: i32,
    biClrUsed: u32, biClrImportant: u32,
}
#[repr(C)]
struct BITMAPINFO { header: BITMAPINFOHEADER, colors: [u32; 3] }

#[repr(C)]
struct TRACKMOUSEEVENT { cbSize: u32, dwFlags: u32, hwndTrack: isize, dwHoverTime: u32 }
#[repr(C)]
struct MARGINS { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct GUID { data1: u32, data2: u16, data3: u16, data4: [u8; 8] }
#[repr(C)]
struct NOTIFYICONDATAW {
    cbSize: u32, hWnd: isize, uID: u32, uFlags: u32, uCallbackMessage: u32,
    hIcon: isize, szTip: [u16; 128], dwState: u32, dwStateMask: u32,
    szInfo: [u16; 256], uTimeout: u32, szInfoTitle: [u16; 64], dwInfoFlags: u32,
    guidItem: GUID, hBalloonIcon: isize,
}
#[repr(C)]
struct OPENFILENAMEW {
    lStructSize: u32, hwndOwner: isize, hInstance: isize, lpstrFilter: *const u16,
    lpstrCustomFilter: *mut u16, nMaxCustFilter: u32, nFilterIndex: u32, lpstrFile: *mut u16,
    nMaxFile: u32, lpstrFileTitle: *mut u16, nMaxFileTitle: u32, lpstrInitialDir: *const u16,
    lpstrTitle: *const u16, Flags: u32, nFileOffset: u16, nFileExtension: u16,
    lpstrDefExt: *const u16, lCustData: isize, lpfnHook: usize, lpTemplateName: *const u16,
    pvReserved: *mut c_void, dwReserved: u32, FlagsEx: u32,
}
#[repr(C)]
struct CHOOSECOLORW {
    lStructSize: u32, hwndOwner: isize, hInstance: isize, rgbResult: u32,
    lpCustColors: *mut u32, Flags: u32, lCustData: isize, lpfnHook: usize, lpTemplateName: *const u16,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(ex: u32, cls: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, menu: isize, inst: isize, param: *mut c_void) -> isize;
    fn DestroyWindow(hwnd: isize) -> i32;
    fn DefWindowProcW(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize;
    fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
    fn UpdateWindow(hwnd: isize) -> i32;
    fn IsWindowVisible(hwnd: isize) -> i32;
    fn IsZoomed(hwnd: isize) -> i32;
    fn GetMessageW(msg: *mut MSG, hwnd: isize, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn DispatchMessageW(msg: *const MSG) -> isize;
    fn PostMessageW(hwnd: isize, msg: u32, wp: usize, lp: isize) -> i32;
    fn PostQuitMessage(code: i32);
    fn SendMessageW(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize;
    fn SetWindowLongPtrW(hwnd: isize, index: i32, value: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: isize, index: i32) -> isize;
    fn SetTimer(hwnd: isize, id: usize, elapse: u32, proc: usize) -> usize;
    fn KillTimer(hwnd: isize, id: usize) -> i32;
    fn InvalidateRect(hwnd: isize, rect: *const RECT, erase: i32) -> i32;
    fn BeginPaint(hwnd: isize, ps: *mut PAINTSTRUCT) -> isize;
    fn EndPaint(hwnd: isize, ps: *const PAINTSTRUCT) -> i32;
    fn GetClientRect(hwnd: isize, rect: *mut RECT) -> i32;
    fn GetWindowRect(hwnd: isize, rect: *mut RECT) -> i32;
    fn ScreenToClient(hwnd: isize, pt: *mut POINT) -> i32;
    fn SetForegroundWindow(hwnd: isize) -> i32;
    fn GetCursorPos(pt: *mut POINT) -> i32;
    fn LoadImageW(inst: isize, name: *const u16, ty: u32, cx: i32, cy: i32, flags: u32) -> isize;
    fn LoadCursorW(inst: isize, name: *const u16) -> isize;
    fn SetCursor(cur: isize) -> isize;
    fn SetFocus(hwnd: isize) -> isize;
    fn GetKeyState(key: i32) -> i16;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetDpiForWindow(hwnd: isize) -> u32;
    fn GetDpiForSystem() -> u32;
    fn SetProcessDPIAware() -> i32;
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
    fn MessageBoxW(hwnd: isize, text: *const u16, cap: *const u16, ty: u32) -> i32;
    fn CreatePopupMenu() -> isize;
    fn AppendMenuW(menu: isize, flags: u32, id: usize, text: *const u16) -> i32;
    fn TrackPopupMenu(menu: isize, flags: u32, x: i32, y: i32, reserved: i32, hwnd: isize, rect: *const RECT) -> i32;
    fn DestroyMenu(menu: isize) -> i32;
    fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn TrackMouseEvent(tme: *mut TRACKMOUSEEVENT) -> i32;
    fn DrawIconEx(hdc: isize, x: i32, y: i32, icon: isize, cx: i32, cy: i32, step: u32, brush: isize, flags: u32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: isize) -> isize;
    fn CreateDIBSection(hdc: isize, bmi: *const BITMAPINFO, usage: u32, bits: *mut *mut c_void, section: isize, offset: u32) -> isize;
    fn CreateCompatibleBitmap(hdc: isize, w: i32, h: i32) -> isize;
    fn SelectObject(hdc: isize, obj: isize) -> isize;
    fn BitBlt(dst: isize, x: i32, y: i32, w: i32, h: i32, src: isize, sx: i32, sy: i32, rop: u32) -> i32;
    fn DeleteDC(hdc: isize) -> i32;
    fn DeleteObject(obj: isize) -> i32;
}

#[link(name = "shell32")]
extern "system" { fn Shell_NotifyIconW(msg: u32, data: *mut NOTIFYICONDATAW) -> i32; }

#[link(name = "comdlg32")]
extern "system" {
    fn GetSaveFileNameW(ofn: *mut OPENFILENAMEW) -> i32;
    fn GetOpenFileNameW(ofn: *mut OPENFILENAMEW) -> i32;
    fn ChooseColorW(cc: *mut CHOOSECOLORW) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: isize, attr: u32, value: *const c_void, size: u32) -> i32;
    fn DwmExtendFrameIntoClientArea(hwnd: isize, margins: *const MARGINS) -> i32;
}

pub struct App {
    pub snap: MemorySnapshot,
    pub live: bool,
    pub snap_path: String,
    pub section: usize,
    pub lang: u8,
    pub auto_refresh: bool,
    pub interval: u64,
    pub pause_when_min: bool,
    pub start_minimized: bool,
    pub autorun: bool,
    pub dark: bool,
    pub settings_open: bool,
    pub menu_empty: bool,
    pub menu_more: bool,
    pub colors: [u32; 4],
    pub find: String,
    pub find_focus: bool,
    pub sort: usize,
    pub sort_desc: bool,
    pub scroll: i32,
    pub hover: u16,
    pub pressed: u16,
    pub hits: Vec<Hit>,
    pub scroll_area: Cell<Gr>,
    pub max_scroll: Cell<i32>,
    pub fonts: theme::Fonts,
    pub scale: f32,
    pub icon_big: isize,
    pub icon_small: isize,
    pub tray: bool,
    pub toast: Option<(String, u32)>,
    pub toast_bad: bool,
    pub err: Option<String>,
    pub buckets: Vec<(&'static str, usize, u64)>,
    pub driver: bool,
    pub is_admin: bool,
    pub exe: String,
    pub client_w: i32,
    pub client_h: i32,
    pub now_ms: u32,
    pub sched: scheduler::Scheduler,
    pub empty_sched: bool,
    pub empty_interval: u64,
    pub empty_keys: String,
    pub empty_sched_sched: scheduler::Scheduler,
    pub settings_tab: u8,
    pub last_empty: Option<String>,
    pub minimized: bool,
    pub hwnd: isize,
    track_leave: bool,
    cust_colors: [u32; 16],
}

fn log(msg: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("G:/Code/NghienCuu/RAMMap-RE-Analysis/rammap-rs/gui-debug.log")
    {
        let _ = writeln!(f, "[{}] {}", win::now_string(), msg);
    }
}

fn screen_w() -> i32 {
    unsafe { GetSystemMetrics(0) }
}
fn screen_h() -> i32 {
    unsafe { GetSystemMetrics(1) }
}

fn dpi_scale(hwnd: isize) -> f32 {
    unsafe {
        let dpi = if hwnd != 0 { GetDpiForWindow(hwnd) } else { GetDpiForSystem() };
        if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 }
    }
}

fn icon_path() -> Option<String> {
    let mut candidates: Vec<String> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("assets/rammap.ico").to_string_lossy().into_owned());
            candidates.push(dir.join("../../assets/rammap.ico").to_string_lossy().into_owned());
        }
    }
    candidates.push(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/rammap.ico").to_string());
    candidates.into_iter().find(|p| std::path::Path::new(p).exists())
}

fn load_icons() -> (isize, isize) {
    unsafe {
        // Linked as resource id 1 by build.rs, so the exe carries the icon even
        // when copied without the assets folder. Flags must be 0 here: with
        // LR_LOADFROMFILE the id would be treated as a file path.
        let inst = GetModuleHandleW(std::ptr::null());
        let id = 1usize as *const u16;
        let big = LoadImageW(inst, id, 1, 32, 32, 0);
        let small = LoadImageW(inst, id, 1, 16, 16, 0);
        if big != 0 && small != 0 {
            log("icon loaded from embedded resource");
            return (big, small);
        }
        if let Some(p) = icon_path() {
            let w = win::to_wide(&p);
            let big = LoadImageW(0, w.as_ptr(), 1, 32, 32, 0x10);
            let small = LoadImageW(0, w.as_ptr(), 1, 16, 16, 0x10);
            if big != 0 && small != 0 {
                log(&format!("icon loaded from {}", p));
                return (big, small);
            }
        }
        (0, 0)
    }
}

fn colorref(v: u32) -> u32 {
    ((v >> 16) & 0xFF) | (v & 0xFF00) | ((v & 0xFF) << 16)
}
fn from_colorref(v: u32) -> u32 {
    0xFF00_0000 | ((v & 0xFF) << 16) | (v & 0xFF00) | ((v >> 16) & 0xFF)
}
fn parse_hex(s: &str) -> Option<u32> {
    u32::from_str_radix(s.trim().trim_start_matches('#'), 16).ok().map(|v| 0xFF00_0000 | (v & 0xFFFFFF))
}

fn driver_present() -> bool {
    unsafe {
        let mut h: isize = 0;
        let key = win::to_wide("SYSTEM\\CurrentControlSet\\Services\\FileInfo");
        let rc = win::RegOpenKeyExW(0x8000_0002u32 as i32 as isize, key.as_ptr(), 0, win::KEY_READ, &mut h);
        if rc == 0 {
            win::RegCloseKey(h);
            true
        } else {
            false
        }
    }
}

fn build_buckets(s: &MemorySnapshot) -> Vec<(&'static str, usize, u64)> {
    // Group each process by the scheduling class Windows reports for it.
    // System/protected processes that refuse the query are simply skipped.
    let defs: [(&'static str, u32); 6] = [
        ("Realtime", 0x100),
        ("High", 0x080),
        ("Above normal", 0x8000),
        ("Normal", 0x020),
        ("Below normal", 0x4000),
        ("Idle", 0x040),
    ];
    let mut out: Vec<(&'static str, usize, u64)> = defs.iter().map(|(n, _)| (*n, 0, 0)).collect();
    for pr in &s.processes {
        let h = unsafe { win::OpenProcess(win::PROCESS_QUERY_LIMITED_INFORMATION, 0, pr.pid) };
        if h == 0 {
            continue;
        }
        let class = unsafe { win::GetPriorityClass(h) };
        unsafe { win::CloseHandle(h) };
        if let Some(i) = defs.iter().position(|(_, v)| *v == class) {
            out[i].1 += 1;
            out[i].2 += pr.working_set_kb;
        }
    }
    out
}

impl App {
    fn new(hwnd: isize) -> App {
        let scale = dpi_scale(hwnd);
        let (icon_big, icon_small) = load_icons();
        let interval = config::get_dword(config::SETTINGS_KEY, "Interval")
            .or_else(|_| config::get_dword(config::SETTINGS_KEY, "IntervalSec"))
            .unwrap_or(5) as u64;
        let interval = scheduler::clamp_interval(interval);
        let mut colors = [0xFFF2C14E, 0xFF7AA7E9, 0xFFE07B7B, 0xFFD6D6D6];
        for (i, (name, fallback)) in config::default_colors().iter().enumerate() {
            colors[i] = config::get_string(config::COLORS_KEY, name)
                .ok()
                .and_then(|s| parse_hex(&s))
                .unwrap_or_else(|| parse_hex(fallback).unwrap_or(colors[i]));
        }
        let mut sched = scheduler::Scheduler::new(interval);
        sched.mark(Instant::now());
        let empty_interval = scheduler::clamp_empty_interval(config::empty_interval_sec());
        let mut empty_sched_sched = scheduler::Scheduler::new_window(empty_interval, 60, 86_400);
        empty_sched_sched.mark(Instant::now());
        App {
            snap: MemorySnapshot::empty(),
            live: true,
            snap_path: String::new(),
            section: (config::get_dword(config::SETTINGS_KEY, "Section").unwrap_or(0) as usize).min(6),
            lang: config::get_dword(config::SETTINGS_KEY, "Language").unwrap_or(1) as u8,
            auto_refresh: config::get_dword(config::SETTINGS_KEY, "AutoRefresh").unwrap_or(0) != 0,
            interval,
            pause_when_min: config::get_dword(config::SETTINGS_KEY, "PauseWhenMinimized").unwrap_or(1) != 0,
            start_minimized: config::get_dword(config::SETTINGS_KEY, "StartMinimized").unwrap_or(0) != 0,
            autorun: config::autorun_status() != "(disabled)",
            dark: config::get_dword(config::SETTINGS_KEY, "Dark").unwrap_or(1) != 0,
            settings_open: false,
            menu_empty: false,
            menu_more: false,
            colors,
            find: String::new(),
            find_focus: false,
            sort: config::get_dword(config::SETTINGS_KEY, "SortColumn").unwrap_or(2) as usize,
            sort_desc: config::get_dword(config::SETTINGS_KEY, "SortDesc").unwrap_or(1) != 0,
            scroll: 0,
            hover: 0,
            pressed: 0,
            hits: Vec::new(),
            scroll_area: Cell::new(Gr::new(0, 0, 0, 0)),
            max_scroll: Cell::new(0),
            fonts: theme::Fonts::build(scale),
            scale,
            icon_big,
            icon_small,
            tray: false,
            toast: None,
            toast_bad: false,
            err: None,
            buckets: Vec::new(),
            driver: driver_present(),
            is_admin: unsafe { win::IsUserAnAdmin() != 0 },
            exe: std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
            client_w: 1,
            client_h: 1,
            now_ms: unsafe { win::GetTickCount64() as u32 },
            sched,
            empty_sched: config::empty_schedule_enabled(),
            empty_interval,
            empty_keys: config::empty_keys(),
            empty_sched_sched,
            settings_tab: 0,
            last_empty: None,
            minimized: false,
            hwnd,
            track_leave: false,
            cust_colors: [0x00FFFFFF; 16],
        }
    }

    pub fn pal(&self) -> theme::Palette {
        if self.dark { theme::DARK } else { theme::LIGHT }
    }

    pub fn tr<'a>(&self, en: &'a str, vi: &'a str) -> &'a str {
        if self.lang == 1 { vi } else { en }
    }

    // Flush every in-memory setting to HKCU so a normal exit keeps the user's choices.
    fn persist_all(&self) {
        let k = config::SETTINGS_KEY;
        self.save_flag("AutoRefresh", self.auto_refresh);
        self.save_flag("PauseWhenMinimized", self.pause_when_min);
        self.save_flag("StartMinimized", self.start_minimized);
        self.save_flag("Dark", self.dark);
        self.save_flag("EmptySchedule", self.empty_sched);
        self.save_flag("Autorun", config::autorun_status() != "(disabled)");
        let _ = config::set_dword(k, "Interval", self.interval as u32);
        let _ = config::set_dword(k, "EmptyIntervalSec", self.empty_interval as u32);
        let _ = config::set_string(k, config::EMPTY_KEYS_KEY, &self.empty_keys);
        let _ = config::set_dword(k, "Language", self.lang as u32);
        let _ = config::set_dword(k, "Section", self.section as u32);
        let _ = config::set_dword(k, "SortColumn", self.sort as u32);
        let _ = config::set_dword(k, "SortDesc", if self.sort_desc { 1 } else { 0 });
        let _ = config::delete_value(k, "IntervalSec");
        for (i, (name, _)) in config::default_colors().iter().enumerate() {
            let _ = config::set_string(config::COLORS_KEY, name, &format!("{:06X}", self.colors[i] & 0xFFFFFF));
        }
    }

    fn clock(&self) -> u32 {
        unsafe { win::GetTickCount64() as u32 }
    }

    fn notify(&mut self, msg: impl Into<String>, bad: bool) {
        self.toast = Some((msg.into(), self.clock()));
        self.toast_bad = bad;
        self.now_ms = self.clock();
    }

    fn collect(&mut self) {
        match collector::collect() {
            Ok(s) => {
                self.snap = s;
                self.live = true;
                self.err = None;
                self.buckets = build_buckets(&self.snap);
                self.sched.mark(Instant::now());
            }
            Err(e) => {
                self.err = Some(e);
            }
        }
    }

    fn save_flag(&self, name: &str, v: bool) {
        let _ = config::set_dword(config::SETTINGS_KEY, name, if v { 1 } else { 0 });
    }

    fn hit_at(&self, x: i32, y: i32) -> u16 {
        for h in self.hits.iter().rev() {
            if h.r.contains(x, y) {
                return h.id;
            }
        }
        0
    }

    fn in_overlay(&self, id: u16) -> bool {
        let menu = self.menu_empty || self.menu_more;
        if menu {
            return (id >= view::ID_EMPTY_BASE && id < view::ID_EMPTY_BASE + 4)
                || id == view::ID_SAVE
                || id == view::ID_OPEN;
        }
        if self.settings_open {
            return matches!(
                id,
                view::ID_SET_CLOSE
                    | view::ID_THEME_DARK
                    | view::ID_THEME_LIGHT
                    | view::ID_AUTO
                    | view::ID_INT_MINUS
                    | view::ID_INT_PLUS
                    | view::ID_PAUSE_MIN
                    | view::ID_AUTORUN
                    | view::ID_START_MIN
                    | view::ID_RESET_COLORS
                    | view::ID_SET_GENERAL
                    | view::ID_SET_SCHEDULE
                    | 120 // language: English
                    | 121 // language: Tiếng Việt
                    | view::ID_EMPTY_SCHED
                    | view::ID_EMPTY_INT_MINUS
                    | view::ID_EMPTY_INT_PLUS
                    | view::ID_EMPTY_RUN_NOW
            ) || (id >= view::ID_COLOR_BASE && id < view::ID_COLOR_BASE + 4)
                || (id >= view::ID_EMPTY_KEY_BASE && id < view::ID_EMPTY_KEY_BASE + 4);
        }
        true
    }

    fn close_overlays(&mut self) {
        self.menu_empty = false;
        self.menu_more = false;
        self.settings_open = false;
    }

    fn activate(&mut self, id: u16) {
        let hwnd = self.hwnd;
        match id {
            view::ID_MIN => unsafe {
                ShowWindow(hwnd, SW_MINIMIZE);
            },
            view::ID_MAX => unsafe {
                if IsZoomed(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                } else {
                    ShowWindow(hwnd, SW_MAXIMIZE);
                }
            },
            view::ID_CLOSE => unsafe {
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
            },
            view::ID_REFRESH => {
                self.collect();
                self.notify("Snapshot refreshed", false);
            }
            view::ID_EMPTY => {
                self.menu_empty = !self.menu_empty;
                self.menu_more = false;
                self.settings_open = false;
            }
            view::ID_MORE => {
                self.menu_more = !self.menu_more;
                self.menu_empty = false;
                self.settings_open = false;
            }
            view::ID_SETTINGS => {
                self.settings_open = !self.settings_open;
                self.menu_empty = false;
                self.menu_more = false;
            }
            view::ID_FIND => {
                self.find_focus = true;
                if self.section != 1 {
                    self.section = 1;
                    self.scroll = 0;
                }
            }
            view::ID_SET_CLOSE => {
                self.settings_open = false;
                self.find_focus = false;
            }
            view::ID_SET_GENERAL => self.settings_tab = 0,
            view::ID_SET_SCHEDULE => self.settings_tab = 1,
            120 => {
                self.lang = 0;
                self.save_flag("Language", false);
                self.notify("Language: English", false);
            }
            121 => {
                self.lang = 1;
                self.save_flag("Language", true);
                self.notify("Ngôn ngữ: Tiếng Việt", false);
            }
            view::ID_EMPTY_SCHED => {
                self.empty_sched = !self.empty_sched;
                self.save_flag(config::EMPTY_SCHEDULE_KEY, self.empty_sched);
                self.empty_sched_sched.mark(Instant::now());
                let on = self.empty_sched;
                self.notify(if on { format!("Scheduled empty on — every {} min", self.empty_interval / 60) } else { "Scheduled empty off".to_string() }, false);
            }
            view::ID_EMPTY_INT_MINUS | view::ID_EMPTY_INT_PLUS => {
                let step: i64 = if id == view::ID_EMPTY_INT_PLUS { 60 } else { -60 };
                self.empty_interval = scheduler::clamp_empty_interval((self.empty_interval as i64 + step).max(60) as u64);
                self.empty_sched_sched.set_window(self.empty_interval, 60, 86_400);
                let _ = config::set_dword(config::SETTINGS_KEY, config::EMPTY_INTERVAL_KEY, self.empty_interval as u32);
                self.notify(format!("Scheduled empty every {} min", self.empty_interval / 60), false);
            }
            view::ID_EMPTY_RUN_NOW => self.run_scheduled_empty(true),
            view::ID_THEME_DARK | view::ID_THEME_LIGHT => {
                self.dark = id == view::ID_THEME_DARK;
                self.save_flag("Dark", self.dark);
            }
            view::ID_AUTO => {
                self.auto_refresh = !self.auto_refresh;
                self.save_flag("AutoRefresh", self.auto_refresh);
                self.sched.mark(Instant::now());
                let on = self.auto_refresh;
                let secs = self.interval;
                self.notify(if on { format!("Auto refresh on — every {}s", secs) } else { "Auto refresh off".to_string() }, false);
            }
            view::ID_INT_MINUS | view::ID_INT_PLUS => {
                let step: i64 = if id == view::ID_INT_PLUS { 1 } else { -1 };
                self.interval = scheduler::clamp_interval((self.interval as i64 + step).max(1) as u64);
                self.sched.set_interval(self.interval);
                let _ = config::set_dword(config::SETTINGS_KEY, "Interval", self.interval as u32);
            }
            view::ID_PAUSE_MIN => {
                self.pause_when_min = !self.pause_when_min;
                self.save_flag("PauseWhenMinimized", self.pause_when_min);
            }
            view::ID_AUTORUN => {
                self.autorun = !self.autorun;
                if self.autorun {
                    match config::enable_autorun(&self.exe, self.start_minimized) {
                        Ok(cmd) => self.notify(format!("Elevated startup task registered: {}", cmd), false),
                        Err(e) => {
                            self.autorun = false;
                            self.notify(format!("Could not register elevated startup: {}", e), true);
                        }
                    }
                } else {
                    match config::disable_autorun() {
                        Ok(()) => self.notify("Elevated startup task removed", false),
                        Err(e) => self.notify(format!("Could not remove startup task: {}", e), true),
                    }
                }
            }
            view::ID_START_MIN => {
                self.start_minimized = !self.start_minimized;
                self.save_flag("StartMinimized", self.start_minimized);
                if self.autorun {
                    let _ = config::enable_autorun(&self.exe, self.start_minimized);
                }
            }
            view::ID_RESET_COLORS => {
                for (i, (name, hex)) in config::default_colors().iter().enumerate() {
                    if let Some(v) = parse_hex(hex) {
                        self.colors[i] = v;
                        let _ = config::set_string(config::COLORS_KEY, name, &format!("{:06X}", v & 0xFFFFFF));
                    }
                }
                self.notify("Palette restored", false);
            }
            view::ID_SAVE => self.save_snapshot(),
            view::ID_OPEN => self.open_snapshot(),
            view::ID_DRIVER_CHECK => {
                self.driver = driver_present();
                self.notify(
                    if self.driver { "FileInfo driver detected" } else { "FileInfo driver still missing" },
                    !self.driver,
                );
            }
            view::ID_SORT_NAME | view::ID_SORT_PID | view::ID_SORT_WS | view::ID_SORT_PRIV => {
                let key = match id {
                    view::ID_SORT_NAME => 0,
                    view::ID_SORT_PID => 1,
                    view::ID_SORT_WS => 2,
                    _ => 3,
                };
                if self.sort == key {
                    self.sort_desc = !self.sort_desc;
                } else {
                    self.sort = key;
                    self.sort_desc = key != 0;
                }
                self.scroll = 0;
            }
            x if x >= view::ID_NAV_BASE && x < view::ID_NAV_BASE + 7 => {
                self.section = (x - view::ID_NAV_BASE) as usize;
                self.scroll = 0;
                self.find_focus = false;
            }
            x if x >= view::ID_EMPTY_BASE && x < view::ID_EMPTY_BASE + 4 => {
                let idx = (x - view::ID_EMPTY_BASE) as usize;
                self.menu_empty = false;
                self.run_empty(idx);
            }
            x if x >= view::ID_COLOR_BASE && x < view::ID_COLOR_BASE + 4 => {
                self.pick_color((x - view::ID_COLOR_BASE) as usize);
            }
            x if (x >= view::ID_EMPTY_KEY_BASE && x < view::ID_EMPTY_KEY_BASE + 4)
                || (x >= view::ID_QUICK_KEY_BASE && x < view::ID_QUICK_KEY_BASE + 4) => {
                let idx = if x >= view::ID_QUICK_KEY_BASE {
                    (x - view::ID_QUICK_KEY_BASE) as usize
                } else {
                    (x - view::ID_EMPTY_KEY_BASE) as usize
                };
                let key = empty::COMMANDS[idx].key;
                match config::toggle_empty_key(key) {
                    Ok(v) => { self.empty_keys = v; }
                    Err(e) => self.notify(format!("Schedule command failed: {}", e), true),
                }
            }
            view::ID_QUICK_RUN => self.run_scheduled_empty(true),
            _ => {}
        }
    }

    fn run_empty(&mut self, idx: usize) {
        let cmd = empty::COMMANDS[idx];
        if !self.is_admin {
            self.notify("Emptying cached lists needs an elevated token", true);
            return;
        }
        match empty::execute(cmd, false) {
            Ok(0) => self.notify(format!("{} — done (NTSTATUS 0)", cmd.label), false),
            Ok(code) => self.notify(format!("{} — NTSTATUS 0x{:08X}", cmd.label, code as u32), true),
            Err(e) => self.notify(format!("{} failed: {}", cmd.label, e), true),
        }
        self.collect();
    }

    /// Executes every selected cache command. Shared by the timer and the Run-now button.
    fn run_scheduled_empty(&mut self, manual: bool) {
        let stamp = win::now_string();
        if !self.is_admin {
            log(&format!("scheduled empty at {} skipped: elevated token required", stamp));
            self.notify("Scheduled empty needs Administrator", true);
            return;
        }
        let keys = self.empty_keys.clone();
        let mut parts: Vec<String> = Vec::new();
        let mut bad = false;
        for key in keys.split(',') {
            if let Some(cmd) = empty::find(key) {
                match empty::execute(cmd, false) {
                    Ok(0) => parts.push(format!("{}: OK", key)),
                    Ok(s) => { parts.push(format!("{}: 0x{:08X}", key, s as u32)); bad = true; }
                    Err(e) => { parts.push(format!("{}: {}", key, e)); bad = true; }
                }
            }
        }
        let summary = format!("Scheduled empty [{}] {}", stamp, parts.join(", "));
        log(&summary);
        self.collect();
        self.last_empty = Some(self.snap.captured_at.clone());
        let msg = if manual { format!("Run now — {}", parts.join(", ")) } else { format!("Scheduled empty — {}", parts.join(", ")) };
        self.notify(msg, bad);
    }

    fn save_snapshot(&mut self) {
        unsafe {
            let mut file = vec![0u16; 1024];
            for (i, c) in "rammap-snapshot.rmp".encode_utf16().enumerate() {
                file[i] = c;
            }
            let filter: Vec<u16> = "RAMMap snapshot (*.rmp)\0*.rmp\0All files (*.*)\0*.*\0\0".encode_utf16().collect();
            let title = win::to_wide("Save memory snapshot");
            let defext = win::to_wide("rmp");
            let mut ofn: OPENFILENAMEW = std::mem::zeroed();
            ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
            ofn.hwndOwner = self.hwnd;
            ofn.lpstrFilter = filter.as_ptr();
            ofn.lpstrFile = file.as_mut_ptr();
            ofn.nMaxFile = file.len() as u32;
            ofn.lpstrTitle = title.as_ptr();
            ofn.lpstrDefExt = defext.as_ptr();
            ofn.Flags = 0x0008_0000 | 0x0000_0002 | 0x0000_0800;
            if GetSaveFileNameW(&mut ofn) == 0 {
                return;
            }
            let n = file.iter().position(|&c| c == 0).unwrap_or(0);
            let path = String::from_utf16_lossy(&file[..n]);
            match xml::save(&self.snap, &path) {
                Ok(()) => {
                    self.snap_path = path.clone();
                    self.live = false;
                    self.notify(format!("Saved {}", path), false);
                }
                Err(e) => self.notify(format!("Save failed: {}", e), true),
            }
        }
    }

    fn open_snapshot(&mut self) {
        unsafe {
            let mut file = vec![0u16; 1024];
            let filter: Vec<u16> = "RAMMap snapshot (*.rmp)\0*.rmp\0All files (*.*)\0*.*\0\0".encode_utf16().collect();
            let title = win::to_wide("Open memory snapshot");
            let mut ofn: OPENFILENAMEW = std::mem::zeroed();
            ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
            ofn.hwndOwner = self.hwnd;
            ofn.lpstrFilter = filter.as_ptr();
            ofn.lpstrFile = file.as_mut_ptr();
            ofn.nMaxFile = file.len() as u32;
            ofn.lpstrTitle = title.as_ptr();
            ofn.Flags = 0x0008_0000 | 0x0000_1000;
            if GetOpenFileNameW(&mut ofn) == 0 {
                return;
            }
            let n = file.iter().position(|&c| c == 0).unwrap_or(0);
            let path = String::from_utf16_lossy(&file[..n]);
            match xml::load(&path) {
                Ok(s) => {
                    self.snap = s;
                    self.live = false;
                    self.snap_path = path;
                    self.buckets = build_buckets(&self.snap);
                    self.err = None;
                    let when = self.snap.captured_at.clone();
                    self.notify(format!("Opened snapshot from {}", when), false);
                }
                Err(e) => self.notify(format!("Open failed: {}", e), true),
            }
        }
    }

    fn pick_color(&mut self, idx: usize) {
        unsafe {
            let mut cc: CHOOSECOLORW = std::mem::zeroed();
            cc.lStructSize = std::mem::size_of::<CHOOSECOLORW>() as u32;
            cc.hwndOwner = self.hwnd;
            cc.rgbResult = colorref(self.colors[idx]);
            cc.lpCustColors = self.cust_colors.as_mut_ptr();
            cc.Flags = 0x0000_0001 | 0x0000_0100;
            if ChooseColorW(&mut cc) == 0 {
                return;
            }
            self.colors[idx] = from_colorref(cc.rgbResult);
            if let Some((name, _)) = config::default_colors().get(idx) {
                let _ = config::set_string(
                    config::COLORS_KEY,
                    name,
                    &format!("{:06X}", self.colors[idx] & 0xFFFFFF),
                );
            }
            self.notify("Color saved to HKCU\\Software\\RamMapRs\\ColorMap", false);
        }
    }

    fn tray_add(&mut self) {
        unsafe {
            let mut data: NOTIFYICONDATAW = std::mem::zeroed();
            data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            data.hWnd = self.hwnd;
            data.uID = 1;
            data.uFlags = 0x01 | 0x02 | 0x04;
            data.uCallbackMessage = WM_TRAY;
            data.hIcon = if self.icon_small != 0 { self.icon_small } else { LoadImageW(0, 32512usize as *const u16, 1, 16, 16, 0) };
            let tip = win::to_wide("RAMMap RS — running minimized");
            for (i, c) in tip.iter().take(127).enumerate() {
                data.szTip[i] = *c;
            }
            if Shell_NotifyIconW(0, &mut data) != 0 {
                self.tray = true;
                log("tray icon added");
            }
        }
    }

    fn tray_remove(&mut self) {
        if !self.tray {
            return;
        }
        unsafe {
            let mut data: NOTIFYICONDATAW = std::mem::zeroed();
            data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            data.hWnd = self.hwnd;
            data.uID = 1;
            Shell_NotifyIconW(2, &mut data);
        }
        self.tray = false;
        log("tray icon removed");
    }

    fn restore(&mut self) {
        self.tray_remove();
        self.minimized = false;
        unsafe {
            ShowWindow(self.hwnd, SW_RESTORE);
            SetForegroundWindow(self.hwnd);
        }
    }

    /// Replays the window's press/release path for one hit id. Used by the
    /// self-test harness so it exercises the same code as a mouse click.
    fn press(&mut self, id: u16) -> bool {
        let (x, y) = match self.hits.iter().rev().find(|h| h.id == id) {
            Some(h) => (h.r.cx(), h.r.cy()),
            None => return false,
        };
        if self.hit_at(x, y) != id {
            return false;
        }
        self.pressed = id;
        let pressed = self.pressed;
        self.pressed = 0;
        self.activate(pressed);
        true
    }

    fn save_to(&mut self, path: &str) -> Result<(), String> {
        xml::save(&self.snap, path)?;
        self.snap_path = path.to_string();
        self.live = false;
        self.notify(format!("Saved {}", path), false);
        Ok(())
    }

    fn load_from(&mut self, path: &str) -> Result<(), String> {
        let snap = xml::load(path)?;
        self.snap = snap;
        self.live = false;
        self.snap_path = path.to_string();
        self.buckets = build_buckets(&self.snap);
        self.err = None;
        Ok(())
    }

    fn tray_menu(&mut self) {
        unsafe {
            let m = CreatePopupMenu();
            AppendMenuW(m, 0, TRAY_RESTORE, win::to_wide("Open RAMMap RS").as_ptr());
            AppendMenuW(m, 0, TRAY_REFRESH, win::to_wide("Refresh now").as_ptr());
            AppendMenuW(m, 0, TRAY_SETTINGS, win::to_wide("Settings").as_ptr());
            AppendMenuW(m, 0x800, 0, std::ptr::null());
            AppendMenuW(m, 0, TRAY_EXIT, win::to_wide("Exit").as_ptr());
            SetForegroundWindow(self.hwnd);
            let mut pt = POINT { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            TrackPopupMenu(m, 0, pt.x, pt.y, 0, self.hwnd, std::ptr::null());
            DestroyMenu(m);
        }
    }

    /// Left-click popup while hidden: one tap to restore, one tap to quit.
    fn tray_exit_menu(&mut self) {
        unsafe {
            let m = CreatePopupMenu();
            AppendMenuW(m, 0, TRAY_RESTORE, win::to_wide("Open RAMMap RS").as_ptr());
            AppendMenuW(m, 0x800, 0, std::ptr::null());
            AppendMenuW(m, 0, TRAY_EXIT, win::to_wide("Exit RAMMap RS").as_ptr());
            SetForegroundWindow(self.hwnd);
            let mut pt = POINT { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            TrackPopupMenu(m, 0, pt.x, pt.y, 0, self.hwnd, std::ptr::null());
            DestroyMenu(m);
        }
    }

    /// Geometry is only trustworthy while the window is visible.
    fn save_window_geometry(&self, hwnd: isize) {
        unsafe {
            if IsWindowVisible(hwnd) == 0 {
                return;
            }
            let mut rc: RECT = std::mem::zeroed();
            if GetWindowRect(hwnd, &mut rc) != 0 {
                let _ = config::set_dword(config::SETTINGS_KEY, "WinX", rc.left.max(0) as u32);
                let _ = config::set_dword(config::SETTINGS_KEY, "WinY", rc.top.max(0) as u32);
                let _ = config::set_dword(config::SETTINGS_KEY, "WinW", (rc.right - rc.left).max(320) as u32);
                let _ = config::set_dword(config::SETTINGS_KEY, "WinH", (rc.bottom - rc.top).max(240) as u32);
            }
        }
    }

    fn update_hover(&mut self, x: i32, y: i32) -> bool {
        let id = if self.in_overlay(u16::MAX) || !(self.menu_empty || self.menu_more || self.settings_open) {
            self.hit_at(x, y)
        } else {
            0
        };
        let id = if self.menu_empty || self.menu_more || self.settings_open {
            if self.in_overlay(id) { id } else { 0 }
        } else {
            id
        };
        if id != self.hover {
            self.hover = id;
            true
        } else {
            false
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.fonts.destroy();
        unsafe {
            if self.icon_big != 0 {
                DeleteObject(self.icon_big);
            }
            if self.icon_small != 0 {
                DeleteObject(self.icon_small);
            }
        }
    }
}

unsafe fn app_ptr(hwnd: isize) -> *mut App {
    GetWindowLongPtrW(hwnd, -21) as *mut App
}

unsafe fn paint_now(hwnd: isize, app: &mut App) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut rc);
    let w = rc.right.max(1);
    let h = rc.bottom.max(1);
    let mdc = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old = SelectObject(mdc, bmp);
    app.paint(mdc);
    BitBlt(hdc, 0, 0, w, h, mdc, 0, 0, 0x00CC_0020);
    SelectObject(mdc, old);
    DeleteObject(bmp);
    DeleteDC(mdc);
    EndPaint(hwnd, &ps);
}

unsafe fn on_hit_test(hwnd: isize, app: &App, lparam: isize) -> isize {
    let sx = (lparam & 0xFFFF) as u16 as i16 as i32;
    let sy = ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32;
    let mut pt = POINT { x: sx, y: sy };
    ScreenToClient(hwnd, &mut pt);
    let w = app.client_w;
    let b = (7.0 * app.scale).round() as i32;
    if IsZoomed(hwnd) == 0 {
        let left = pt.x < b;
        let right = pt.x >= w - b;
        let top = pt.y < b;
        let bottom = pt.y >= app.client_h - b;
        if top && left { return HTTOPLEFT; }
        if top && right { return HTTOPRIGHT; }
        if bottom && left { return HTBOTTOMLEFT; }
        if bottom && right { return HTBOTTOMRIGHT; }
        if left { return HTLEFT; }
        if right { return HTRIGHT; }
        if top { return HTTOP; }
        if bottom { return HTBOTTOM; }
    }
    let th = (theme::TITLE_H as f32 * app.scale).round() as i32;
    if pt.y < th {
        let bw = (46.0 * app.scale).round() as i32;
        if pt.x >= w - bw * 3 {
            return HTCLIENT;
        }
        return HTCAPTION;
    }
    HTCLIENT
}

unsafe extern "system" fn wnd_proc(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize {
    match msg {
        WM_CREATE => {
            let mut app = Box::new(App::new(hwnd));
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            app.client_w = rc.right;
            app.client_h = rc.bottom;
            app.collect();
            app.buckets = build_buckets(&app.snap);
            let ptr = Box::into_raw(app);
            SetWindowLongPtrW(hwnd, -21, ptr as isize);
            SetTimer(hwnd, 1, 200, 0);
            SetTimer(hwnd, 2, 1000, 0);
            unsafe {
                let dark: i32 = if (*ptr).dark { 1 } else { 0 };
                DwmSetWindowAttribute(hwnd, 20, &dark as *const i32 as *const c_void, 4);
                let corner: i32 = 2;
                DwmSetWindowAttribute(hwnd, 33, &corner as *const i32 as *const c_void, 4);
            }
            log("window created");
            if START_MIN.load(Ordering::SeqCst) {
                (*ptr).minimized = true;
                (*ptr).tray_add();
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_SIZE => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let mut rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut rc);
                (*app).client_w = rc.right.max(1);
                (*app).client_h = rc.bottom.max(1);
                if wparam == 1 {
                    (*app).minimized = true;
                    (*app).tray_add();
                    ShowWindow(hwnd, SW_HIDE);
                    log("minimized to tray");
                } else if wparam == 0 {
                    (*app).minimized = false;
                }
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_PAINT => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                paint_now(hwnd, &mut *app);
            } else {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                EndPaint(hwnd, &ps);
                let _ = hdc;
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_PRINTCLIENT => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let mut rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut rc);
                (*app).client_w = rc.right.max(1);
                (*app).client_h = rc.bottom.max(1);
                (*app).paint(wparam as isize);
            }
            0
        }
        WM_TIMER => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let now = Instant::now();
                let a = &mut *app;
                a.now_ms = a.clock();
                let mut repaint = false;
                if wparam == 1 {
                    let mut due = false;
                    let paused = a.pause_when_min && a.minimized;
                    if a.auto_refresh && !paused && a.sched.due(now) {
                        a.sched.mark(now);
                        due = true;
                    }
                    if due {
                        a.collect();
                        log(&format!("auto refresh tick at {}", a.snap.captured_at));
                        repaint = true;
                    }
                } else if wparam == 2 {
                    if a.empty_sched && a.empty_sched_sched.due(now) {
                        a.empty_sched_sched.mark(now);
                        let keys = a.empty_keys.clone();
                        log(&format!("scheduled empty tick at {} keys={}", win::now_string(), keys));
                        a.run_scheduled_empty(false);
                        repaint = true;
                    }
                }
                if let Some((_, born)) = &a.toast {
                    if a.now_ms.saturating_sub(*born) > 4400 {
                        a.toast = None;
                        repaint = true;
                    }
                }
                if repaint {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let x = (lparam & 0xFFFF) as u16 as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32;
                let a = &mut *app;
                if !a.track_leave {
                    let mut t = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: 2,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut t);
                    a.track_leave = true;
                }
                if a.update_hover(x, y) {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_MOUSELEAVE => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                (*app).track_leave = false;
                if (*app).hover != 0 {
                    (*app).hover = 0;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_LBUTTONDOWN => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let x = (lparam & 0xFFFF) as u16 as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32;
                let a = &mut *app;
                if a.settings_open && x < a.client_w - (theme::DRAWER_W as f32 * a.scale).round() as i32 {
                    a.settings_open = false;
                }
                let id = a.hit_at(x, y);
                let overlay = a.menu_empty || a.menu_more || a.settings_open;
                if overlay && !a.in_overlay(id) {
                    a.menu_empty = false;
                    a.menu_more = false;
                    a.pressed = 0;
                } else {
                    a.pressed = id;
                }
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONUP => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let x = (lparam & 0xFFFF) as u16 as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32;
                let a = &mut *app;
                let id = a.hit_at(x, y);
                let pressed = a.pressed;
                a.pressed = 0;
                if pressed != 0 && pressed == id {
                    a.activate(id);
                }
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_MOUSEWHEEL => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let a = &mut *app;
                let mut pt = POINT {
                    x: (lparam & 0xFFFF) as u16 as i16 as i32,
                    y: ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32,
                };
                ScreenToClient(hwnd, &mut pt);
                if a.scroll_area.get().contains(pt.x, pt.y) {
                    let delta = ((wparam >> 16) & 0xFFFF) as u16 as i16 as i32;
                    let step = -delta / 120 * 3;
                    a.scroll = (a.scroll + step).clamp(0, a.max_scroll.get());
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_KEYDOWN => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let a = &mut *app;
                let ctrl = GetKeyState(0x11) < 0;
                match wparam as u32 {
            0x74 => {
                a.collect();
                log(&format!("F5 refresh at {}", a.snap.captured_at));
                a.notify("Snapshot refreshed (F5)", false);
            }
            0x1B => {
                if a.settings_open || a.menu_empty || a.menu_more {
                    a.close_overlays();
                } else if a.find_focus || !a.find.is_empty() {
                    a.find.clear();
                    a.find_focus = false;
                }
            }
            0x46 if ctrl => {
                a.section = 1;
                a.find_focus = true;
            }
            0x53 if ctrl => a.save_snapshot(),
            0x4F if ctrl => a.open_snapshot(),
            0x28 => a.scroll = (a.scroll + 1).clamp(0, a.max_scroll.get()),
            0x26 => a.scroll = (a.scroll - 1).clamp(0, a.max_scroll.get()),
                    _ => {}
                }
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_CHAR => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let a = &mut *app;
                if a.find_focus {
                    let c = wparam as u32;
                    if c == 8 {
                        a.find.pop();
                    } else if c >= 32 && c != 127 {
                        if let Some(ch) = char::from_u32(c) {
                            if a.find.chars().count() < 64 {
                                a.find.push(ch);
                            }
                        }
                    } else if c == 13 || c == 27 {
                        a.find_focus = false;
                    }
                    a.scroll = 0;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_SETCURSOR => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                let hit = on_hit_test(hwnd, &*app, ((pt.x as isize) & 0xFFFF) | ((pt.y as isize) << 16));
                let (cur, _) = match hit {
                    HTLEFT | HTRIGHT => (32644usize, 0),
                    HTTOP | HTBOTTOM => (32645, 0),
                    HTTOPLEFT | HTBOTTOMRIGHT => (32642, 0),
                    HTTOPRIGHT | HTBOTTOMLEFT => (32643, 0),
                    _ => (32512, 0),
                };
                SetCursor(LoadCursorW(0, cur as *const u16));
                return 1;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_GETMINMAXINFO => {
            let app = app_ptr(hwnd);
            let mmi = &mut *(lparam as *mut MINMAXINFO);
            let s = if app.is_null() { 1.0 } else { (*app).scale };
            mmi.ptMinTrackSize = POINT { x: (900.0 * s) as i32, y: (600.0 * s) as i32 };
            mmi.ptMaxPosition = POINT { x: 0, y: 0 };
            mmi.ptMaxSize = POINT { x: (screen_w() as f32 * s.min(1.0)) as i32, y: (screen_h() as f32 * s.min(1.0)) as i32 };
            mmi.ptMaxTrackSize = POINT { x: (4000.0 * s) as i32, y: (3000.0 * s) as i32 };
            0
        }
        WM_NCCALCSIZE => {
            if wparam != 0 { 0 } else { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_NCHITTEST => {
            let app = app_ptr(hwnd);
            if app.is_null() {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            } else {
                on_hit_test(hwnd, &*app, lparam)
            }
        }
        WM_DPICHANGED => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let a = &mut *app;
                let new_scale = dpi_scale(hwnd);
                if (new_scale - a.scale).abs() > 0.01 {
                    a.scale = new_scale;
                    a.fonts.destroy();
                    a.fonts = theme::Fonts::build(new_scale);
                }
                let r = &*(lparam as *const RECT);
                SetWindowPos(hwnd, 0, r.left, r.top, r.right - r.left, r.bottom - r.top, 0x0004);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_COMMAND => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                let a = &mut *app;
                match wparam & 0xFFFF {
                    TRAY_RESTORE => a.restore(),
                    TRAY_REFRESH => {
                        a.collect();
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    TRAY_SETTINGS => {
                        a.restore();
                        a.settings_open = true;
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    TRAY_EXIT => {
                        PostMessageW(hwnd, WM_APP_EXIT, 0, 0);
                    }
                    _ => {}
                }
            }
            0
        }
        WM_TRAY => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                match lparam as u32 {
                    0x0202 => (*app).tray_exit_menu(),
                    0x0205 => (*app).tray_menu(),
                    _ => {}
                }
            }
            0
        }
        WM_CLOSE => {
            // The titlebar X now minimises to the tray. Real exit is a separate message.
            let app = app_ptr(hwnd);
            if !app.is_null() {
                (*app).save_window_geometry(hwnd);
                (*app).tray_add();
                (*app).minimized = true;
                ShowWindow(hwnd, SW_HIDE);
                log("close button minimized to tray");
            }
            0
        }
        WM_APP_EXIT => {
            let app = app_ptr(hwnd);
            if !app.is_null() {
                (*app).save_window_geometry(hwnd);
            }
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, 1);
            KillTimer(hwnd, 2);
            let app = app_ptr(hwnd);
            if !app.is_null() {
                (*app).persist_all();
                (*app).tray_remove();
                drop(Box::from_raw(app));
                SetWindowLongPtrW(hwnd, -21, 0);
            }
            PostQuitMessage(0);
            log("window destroyed; settings persisted");
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn render_to_file(path: &str, w: i32, h: i32, section: usize, dark: bool, overlay: &str, lang: i8) -> bool {
    use std::io::Write;
    gfx::init();
    let mut app = Box::new(App::new(0));
    app.client_w = w;
    app.client_h = h;
    app.section = section.min(6);
    app.dark = dark;
    if lang >= 0 {
        app.lang = lang as u8;
    }
    match overlay {
        "drawer" => app.settings_open = true,
        "schedule" => { app.settings_open = true; app.settings_tab = 1; },
        "empty" => app.menu_empty = true,
        "more" => app.menu_more = true,
        _ => {}
    }
    app.collect();
    app.buckets = build_buckets(&app.snap);
    let screen = GetDC(0);
    let mut bi: BITMAPINFO = std::mem::zeroed();
    bi.header.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bi.header.biWidth = w;
    bi.header.biHeight = -h;
    bi.header.biPlanes = 1;
    bi.header.biBitCount = 32;
    bi.header.biCompression = 0;
    let mut bits: *mut c_void = std::ptr::null_mut();
    let dib = CreateDIBSection(screen, &bi, 0, &mut bits, 0, 0);
    if dib == 0 || bits.is_null() {
        log(&format!("render: CreateDIBSection failed err={}", win::GetLastError()));
        return false;
    }
    let mdc = CreateCompatibleDC(screen);
    let old = SelectObject(mdc, dib);
    app.paint(mdc);
    let stride = (w * 4) as usize;
    let mut out: Vec<u8> = Vec::with_capacity(54 + stride * h as usize);
    let file_size = 54u32 + (stride * h as usize) as u32;
    out.extend_from_slice(&0x4D42u16.to_le_bytes());
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&(-h).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    std::slice::from_raw_parts(bits as *const u8, stride * h as usize)
        .iter()
        .for_each(|b| out.push(*b));
    SelectObject(mdc, old);
    DeleteObject(dib);
    DeleteDC(mdc);
    ReleaseDC(0, screen);
    match std::fs::File::create(path) {
        Ok(mut f) => match f.write_all(&out) {
            Ok(()) => true,
            Err(e) => {
                log(&format!("render: write failed {}", e));
                false
            }
        },
        Err(e) => {
            log(&format!("render: create failed {} ({})", e, path));
            false
        }
    }
}

/// Paints one frame into a throwaway bitmap so hit rectangles are rebuilt,
/// mirroring what WM_PAINT does before each mouse event.
unsafe fn offscreen_paint(app: &mut App, w: i32, h: i32) {
    let screen = GetDC(0);
    let mut bi: BITMAPINFO = std::mem::zeroed();
    bi.header.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bi.header.biWidth = w;
    bi.header.biHeight = -h;
    bi.header.biPlanes = 1;
    bi.header.biBitCount = 32;
    let mut bits: *mut c_void = std::ptr::null_mut();
    let dib = CreateDIBSection(screen, &bi, 0, &mut bits, 0, 0);
    if dib == 0 {
        ReleaseDC(0, screen);
        return;
    }
    let mdc = CreateCompatibleDC(screen);
    let old = SelectObject(mdc, dib);
    app.client_w = w;
    app.client_h = h;
    app.paint(mdc);
    SelectObject(mdc, old);
    DeleteObject(dib);
    DeleteDC(mdc);
    ReleaseDC(0, screen);
}

unsafe fn gui_selftest(out_path: &str) -> i32 {
    use std::io::Write;
    gfx::init();
    let mut app = Box::new(App::new(0));
    let mut log_lines: Vec<String> = Vec::new();
    let mut n = 0usize;
    let mut bad = 0usize;
    macro_rules! check {
        ($cond:expr, $label:expr) => {{
            n += 1;
            let ok = $cond;
            if !ok {
                bad += 1;
            }
            log_lines.push(format!(
                "GUI-SELFTEST {:02} {} {}",
                n,
                if ok { "PASS" } else { "FAIL" },
                $label
            ));
        }};
    }

    app.collect();
    app.buckets = build_buckets(&app.snap);
    offscreen_paint(&mut app, 1180, 780);
    check!(app.snap.process_count > 0 && !app.snap.processes.is_empty(), "collect returns live processes");

    for i in 0..7usize {
        app.section = 0;
        offscreen_paint(&mut app, 1180, 780);
        let hit = app.press(view::ID_NAV_BASE + i as u16);
        offscreen_paint(&mut app, 1180, 780);
        check!(hit && app.section == i, &format!("sidebar opens section {} ({})", i, theme::SECTION_NAMES[i]));
    }

    app.section = 0;
    offscreen_paint(&mut app, 1180, 780);
    let before = app.snap.captured_at.clone();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let refreshed = app.press(view::ID_REFRESH);
    offscreen_paint(&mut app, 1180, 780);
    check!(
        refreshed && app.snap.captured_at != before && app.snap.process_count > 0,
        "Refresh button re-samples memory counters"
    );

    let hits_refresh = app.toast.as_ref().map(|t| t.0.contains("Snapshot refreshed")).unwrap_or(false);
    check!(hits_refresh, "Refresh shows confirmation toast");

    offscreen_paint(&mut app, 1180, 780);
    let opened = app.press(view::ID_SETTINGS);
    offscreen_paint(&mut app, 1180, 780);
    check!(opened && app.settings_open, "Settings drawer opens from the header");

    let auto_before = app.auto_refresh;
    let toggled = app.press(view::ID_AUTO);
    offscreen_paint(&mut app, 1180, 780);
    check!(toggled && app.auto_refresh == !auto_before, "Auto-refresh checkbox toggles");
    check!(
        config::get_dword(config::SETTINGS_KEY, "AutoRefresh").unwrap_or(9) == if app.auto_refresh { 1 } else { 0 },
        r"Auto-refresh state persists to HKCU\Software\RamMapRs"
    );

    let iv0 = app.interval;
    app.press(view::ID_INT_PLUS);
    offscreen_paint(&mut app, 1180, 780);
    app.press(view::ID_INT_MINUS);
    offscreen_paint(&mut app, 1180, 780);
    check!(app.interval == iv0 && app.sched.interval == iv0, "Interval +/- steps the scheduler by one second");

    let pause_before = app.pause_when_min;
    app.press(view::ID_PAUSE_MIN);
    offscreen_paint(&mut app, 1180, 780);
    check!(app.pause_when_min != pause_before, "Pause-when-minimized checkbox toggles");

    if !app.start_minimized {
        app.press(view::ID_START_MIN);
        offscreen_paint(&mut app, 1180, 780);
    }
    let run_before = config::autorun_status();
    let start_min_before = app.start_minimized;
    if config::autorun_task_exists(config::AUTORUN_TASK) || run_before.contains("rammap-rs.exe") {
        let _ = config::disable_autorun();
        app.autorun = false;
    }
    let run_on = app.press(view::ID_AUTORUN);
    offscreen_paint(&mut app, 1180, 780);
    let run_cmd = config::autorun_status();
    let toast = app.toast.as_ref().map(|t| t.0.clone()).unwrap_or_default();
    check!(
        run_on && app.autorun && config::autorun_task_exists(config::AUTORUN_TASK) && run_cmd.contains("highest privileges"),
        &format!("Start with Windows registers elevated logon task (press={} state={} cmd={:?} toast={:?})", run_on, app.autorun, run_cmd, toast)
    );
    let run_off = app.press(view::ID_AUTORUN);
    offscreen_paint(&mut app, 1180, 780);
    check!(
        run_off && !app.autorun && !config::autorun_task_exists(config::AUTORUN_TASK),
        &format!("Start with Windows checkbox removes the elevated task again (press={} cmd={:?})", run_off, config::autorun_status())
    );

    let dark_before = app.dark;
    let other = if dark_before { view::ID_THEME_LIGHT } else { view::ID_THEME_DARK };
    let back = if dark_before { view::ID_THEME_DARK } else { view::ID_THEME_LIGHT };
    app.press(other);
    offscreen_paint(&mut app, 1180, 780);
    let flipped = app.dark != dark_before;
    app.press(back);
    offscreen_paint(&mut app, 1180, 780);
    check!(flipped && app.dark == dark_before, "Theme switch repaints in both modes");

    let saved = format!("{}.rmp", out_path);
    let save_res = app.save_to(&saved);
    offscreen_paint(&mut app, 1180, 780);
    let count_saved = app.snap.process_count;
    let load_res = app.load_from(&saved);
    offscreen_paint(&mut app, 1180, 780);
    check!(
        save_res.is_ok() && load_res.is_ok() && app.snap.process_count == count_saved && !app.live,
        "Save and reopen snapshot keeps every counter"
    );
    let _ = std::fs::remove_file(&saved);

    app.press(view::ID_SET_CLOSE);
    offscreen_paint(&mut app, 1180, 780);
    check!(!app.settings_open, "Close button dismisses the settings drawer");

    app.collect();
    app.press(view::ID_EMPTY);
    offscreen_paint(&mut app, 1180, 780);
    let empty_items = (0..4u16)
        .filter(|i| app.hits.iter().any(|h| h.id == view::ID_EMPTY_BASE + i))
        .count();
    check!(app.menu_empty && empty_items == 4, "Empty menu lists four cache commands");
    app.press(view::ID_EMPTY);
    offscreen_paint(&mut app, 1180, 780);

    app.section = 5;
    offscreen_paint(&mut app, 1180, 780);
    let drv = app.press(view::ID_DRIVER_CHECK);
    offscreen_paint(&mut app, 1180, 780);
    check!(drv && app.toast.is_some(), "Driver re-check reports FileInfo state");

    app.hover = view::ID_SORT_PID;
    app.section = 1;
    offscreen_paint(&mut app, 1180, 780);
    let sort_hit = app.press(view::ID_SORT_PID);
    offscreen_paint(&mut app, 1180, 780);
    check!(sort_hit && app.sort == 1, "Column header click sorts by PID");

    app.press(view::ID_FIND);
    offscreen_paint(&mut app, 1180, 780);
    check!(app.section == 1 && app.find_focus, "Find field focuses the process filter");

    app.press(view::ID_VIEW_ALL);
    offscreen_paint(&mut app, 1180, 780);
    check!(app.section == 1, "View-all footer jumps to the process list");

    // Scheduled empty: state, drawer tab, persistence, command chips, manual run.
    let sched_before = app.empty_sched;
    let iv_before = app.empty_interval;
    let keys_before = app.empty_keys.clone();
    offscreen_paint(&mut app, 1180, 780);
    let op = app.press(view::ID_SETTINGS);
    offscreen_paint(&mut app, 1180, 780);
    let tab = app.press(view::ID_SET_SCHEDULE);
    offscreen_paint(&mut app, 1180, 780);
    check!(op && tab && app.settings_tab == 1, "Settings opens the Schedule tab");

    let chip_hits = (0..4u16)
        .filter(|i| app.hits.iter().any(|h| h.id == view::ID_EMPTY_KEY_BASE + i))
        .count();
    check!(chip_hits == 4, "Schedule tab exposes all four cache commands");

    let toggled = app.press(view::ID_EMPTY_SCHED);
    offscreen_paint(&mut app, 1180, 780);
    check!(toggled && app.empty_sched == !sched_before, "Schedule on/off switch toggles");
    check!(
        config::get_dword(config::SETTINGS_KEY, config::EMPTY_SCHEDULE_KEY).unwrap_or(9) == if app.empty_sched { 1 } else { 0 },
        "Schedule flag persists to HKCU"
    );

    app.press(view::ID_EMPTY_INT_PLUS);
    offscreen_paint(&mut app, 1180, 780);
    check!(
        app.empty_interval == scheduler::clamp_empty_interval(iv_before + 60) && app.empty_sched_sched.interval == app.empty_interval,
        "Schedule interval steps one minute and moves the timer"
    );
    check!(
        config::get_dword(config::SETTINGS_KEY, config::EMPTY_INTERVAL_KEY).unwrap_or(0) as u64 == app.empty_interval,
        "Schedule interval persists to HKCU"
    );

    let choices = ["ew", "em", "et", "e0"];
    let off_idx = (0..4usize)
        .find(|i| !keys_before.split(',').any(|k| k == choices[*i]))
        .unwrap_or(0);
    let chip = app.press(view::ID_EMPTY_KEY_BASE + off_idx as u16);
    offscreen_paint(&mut app, 1180, 780);
    check!(chip && app.empty_keys != keys_before, "Command chip changes the selected cache list");
    check!(
        config::get_string(config::SETTINGS_KEY, config::EMPTY_KEYS_KEY).unwrap_or_default() == app.empty_keys,
        "Selected commands persist to HKCU"
    );

    let admin = unsafe { win::IsUserAnAdmin() } != 0;
    app.press(view::ID_EMPTY_RUN_NOW);
    offscreen_paint(&mut app, 1180, 780);
    if admin {
        check!(app.last_empty.is_some() && app.toast.is_some(), "Run-now executes the selected Empty commands");
    } else {
        check!(app.toast.is_some(), "Run-now reports the Administrator requirement");
    }

    // Quick Empty row on the main toolbar uses the same persisted selection.
    let quick_hits = (0..4u16)
        .filter(|i| app.hits.iter().any(|h| h.id == view::ID_QUICK_KEY_BASE + i))
        .count();
    check!(quick_hits == 4, "Main toolbar exposes all four quick Empty chips");
    check!(app.hits.iter().any(|h| h.id == view::ID_QUICK_RUN), "Main toolbar exposes quick Run now");
    let quick_toggle = app.press(view::ID_QUICK_KEY_BASE + off_idx as u16);
    offscreen_paint(&mut app, 1180, 780);
    check!(quick_toggle, "Quick chip is clickable from the main toolbar");
    check!(
        config::get_string(config::SETTINGS_KEY, config::EMPTY_KEYS_KEY).unwrap_or_default() == app.empty_keys,
        "Quick chip persists EmptyKeys to HKCU"
    );
    app.press(view::ID_QUICK_RUN);
    offscreen_paint(&mut app, 1180, 780);
    if admin {
        check!(app.last_empty.is_some() && app.toast.is_some(), "Quick Run now executes the selected Empty commands");
    } else {
        check!(app.toast.is_some(), "Quick Run now reports the Administrator requirement");
    }

    // Language modes and exit persistence.
    let lang_before = app.lang;
    let section_now = app.section;
    let sort_now = app.sort;
    let desc_now = app.sort_desc;
    app.press(view::ID_SETTINGS);
    app.press(view::ID_SET_GENERAL);
    offscreen_paint(&mut app, 1180, 780);
    app.press(view::ID_LANG_EN);
    offscreen_paint(&mut app, 1180, 780);
    check!(app.lang == 0 && config::get_dword(config::SETTINGS_KEY, "Language").unwrap_or(9) == 0, "English mode button persists Language=0");
    app.press(view::ID_LANG_VI);
    offscreen_paint(&mut app, 1180, 780);
    check!(app.lang == 1 && config::get_dword(config::SETTINGS_KEY, "Language").unwrap_or(9) == 1, "Vietnamese mode button persists Language=1");
    let _ = config::delete_value(config::SETTINGS_KEY, "Language");
    let fresh = App::new(0);
    check!(fresh.lang == 1, "Default language is Vietnamese when unset");
    let _ = config::set_dword(config::SETTINGS_KEY, "Language", lang_before as u32);
    app.lang = lang_before;
    app.section = 4;
    app.sort = 3;
    app.sort_desc = false;
    app.persist_all();
    check!(
        config::get_dword(config::SETTINGS_KEY, "Section").unwrap_or(9) == 4
            && config::get_dword(config::SETTINGS_KEY, "SortColumn").unwrap_or(9) == 3
            && config::get_dword(config::SETTINGS_KEY, "SortDesc").unwrap_or(9) == 0
            && config::get_dword(config::SETTINGS_KEY, "Language").unwrap_or(9) == lang_before as u32
            && config::get_dword(config::SETTINGS_KEY, "_interval_probe_missing").is_err(),
        "persist_all writes language, section, sort and other settings on exit"
    );
    app.section = section_now;
    app.sort = sort_now;
    app.sort_desc = desc_now;
    let _ = config::set_dword(config::SETTINGS_KEY, "Section", section_now as u32);
    let _ = config::set_dword(config::SETTINGS_KEY, "SortColumn", sort_now as u32);
    let _ = config::set_dword(config::SETTINGS_KEY, "SortDesc", if desc_now { 1 } else { 0 });
    offscreen_paint(&mut app, 1180, 780);

    // Restore the user's settings so selftest leaves no state behind.
    let _ = config::set_dword(config::SETTINGS_KEY, config::EMPTY_SCHEDULE_KEY, if sched_before { 1 } else { 0 });
    let _ = config::set_dword(config::SETTINGS_KEY, config::EMPTY_INTERVAL_KEY, iv_before as u32);
    let _ = config::set_empty_keys(&keys_before);
    app.empty_sched = sched_before;
    app.empty_interval = iv_before;
    app.empty_keys = keys_before;
    app.empty_sched_sched.set_window(iv_before, 60, 86_400);
    app.press(view::ID_SET_GENERAL);
    app.press(view::ID_SET_CLOSE);
    offscreen_paint(&mut app, 1180, 780);

    if run_before.contains("highest privileges") || run_before.contains("rammap-rs.exe") {
        let _ = config::enable_autorun(&app.exe, start_min_before);
    }
    app.start_minimized = start_min_before;
    let _ = config::set_dword(config::SETTINGS_KEY, "StartMinimized", if start_min_before { 1 } else { 0 });

    for line in &log_lines {
        log(line);
    }
    let summary = if bad == 0 {
        format!("GUI-SELFTEST: ALL PASS ({}/{})", n - bad, n)
    } else {
        format!("GUI-SELFTEST: {} FAILED of {}", bad, n)
    };
    log(&summary);
    let mut body = log_lines.join("\r\n");
    body.push_str("\r\n");
    body.push_str(&summary);
    body.push_str("\r\n");
    if let Ok(mut f) = std::fs::File::create(out_path) {
        let _ = f.write_all(body.as_bytes());
    }
    if bad == 0 {
        0
    } else {
        1
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // Headless harness modes stay non-elevated; every real launch requests
    // Administrator so the Empty commands and startup task work immediately.
    if unsafe { win::IsUserAnAdmin() } == 0
        && !args.iter().any(|a| a == "--gui-selftest" || a == "--render")
        && win::elevate_current(&args[1..])
    {
        return;
    }
    if args.iter().any(|a| a == "--gui-selftest") {
        let out = args
            .iter()
            .position(|a| a == "--gui-selftest")
            .and_then(|i| args.get(i + 1))
            .cloned()
            .unwrap_or_else(|| "gui-selftest.txt".to_string());
        unsafe {
            SetProcessDPIAware();
            let code = gui_selftest(&out);
            std::process::exit(code);
        }
    }
    if args.iter().any(|a| a == "--minimized") {
        START_MIN.store(true, Ordering::SeqCst);
    }
    if let Some(pos) = args.iter().position(|a| a == "--render") {
        let path = args.get(pos + 1).cloned().unwrap_or_else(|| "render.bmp".to_string());
        let w: i32 = args.get(pos + 2).and_then(|s| s.parse().ok()).unwrap_or(1180);
        let h: i32 = args.get(pos + 3).and_then(|s| s.parse().ok()).unwrap_or(780);
        let section = args
            .iter()
            .position(|a| a == "--section")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse().ok())
            .unwrap_or(0usize);
        let dark = !args.iter().any(|a| a == "--light");
        let lang = args
            .iter()
            .position(|a| a == "--lang")
            .and_then(|i| args.get(i + 1))
            .map(|s| if s == "en" { 0i8 } else { 1i8 })
            .unwrap_or(-1i8);
        let overlay = args
            .iter()
            .position(|a| a == "--overlay")
            .and_then(|i| args.get(i + 1))
            .map(|s| s.as_str())
            .unwrap_or("");
        unsafe {
            SetProcessDPIAware();
            let ok = render_to_file(&path, w, h, section, dark, overlay, lang);
            log(&format!(
                "render {} {}x{} section={} dark={} overlay={} lang={} -> {}",
                path, w, h, section, dark, overlay, if lang < 0 { "registry" } else if lang == 0 { "en" } else { "vi" }, ok
            ));
        }
        return;
    }
    unsafe {
        SetProcessDPIAware();
        gfx::init();
        let inst = GetModuleHandleW(std::ptr::null());
        let (icon_big, icon_small) = load_icons();
        let cls = win::to_wide("RamMapRsWindow");
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.style = CS_DBLCLKS | CS_DROPSHADOW;
        wc.lpfnWndProc = wnd_proc as *const () as usize;
        wc.hInstance = inst;
        wc.hIcon = icon_big;
        wc.hIconSm = icon_small;
        wc.hCursor = LoadCursorW(0, 32512usize as *const u16);
        wc.lpszClassName = cls.as_ptr();
        if RegisterClassExW(&wc) == 0 {
            log(&format!("RegisterClassExW failed err={}", win::GetLastError()));
            return;
        }
        let s = dpi_scale(0);
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let saved_x = config::get_dword(config::SETTINGS_KEY, "WinX").ok().map(|v| v as i32);
        let saved_y = config::get_dword(config::SETTINGS_KEY, "WinY").ok().map(|v| v as i32);
        let saved_w = config::get_dword(config::SETTINGS_KEY, "WinW").ok().map(|v| v as i32);
        let saved_h = config::get_dword(config::SETTINGS_KEY, "WinH").ok().map(|v| v as i32);
        let ww = saved_w.filter(|v| *v >= 320 && *v <= sw).unwrap_or(((1100.0 * s) as i32).min(sw - 80));
        let wh = saved_h.filter(|v| *v >= 240 && *v <= sh).unwrap_or(((740.0 * s) as i32).min(sh - 80));
        let wx = saved_x.filter(|v| *v >= 0 && *v + ww <= sw).unwrap_or((sw - ww) / 2);
        let wy = saved_y.filter(|v| *v >= 0 && *v + wh <= sh).unwrap_or((sh - wh) / 2);
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            cls.as_ptr(),
            win::to_wide("RAMMap RS").as_ptr(),
            WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU,
            wx,
            wy,
            ww,
            wh,
            0,
            0,
            inst,
            std::ptr::null_mut(),
        );
        if hwnd == 0 {
            log(&format!("CreateWindowExW failed err={}", win::GetLastError()));
            return;
        }
        log(&format!("window {} created at {}x{} scale={}", hwnd, ww, wh, s));
        if !START_MIN.load(Ordering::SeqCst) {
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            SetForegroundWindow(hwnd);
        }
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, 0, 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
