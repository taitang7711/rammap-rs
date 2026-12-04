use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;

pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
pub const PROCESS_VM_READ: u32 = 0x0010;
pub const TOKEN_QUERY: u32 = 0x0008;
pub const TOKEN_ADJUST_PRIVILEGES: u32 = 0x0020;
pub const SE_PRIVILEGE_ENABLED: u32 = 0x0002;
pub const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as i32 as isize;
pub const KEY_READ: u32 = 0x20019;
pub const KEY_WRITE: u32 = 0x20006;
pub const REG_SZ: u32 = 1;
pub const REG_DWORD: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct LUID { pub LowPart: u32, pub HighPart: i32 }

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct LUID_AND_ATTRIBUTES { pub Luid: LUID, pub Attributes: u32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TOKEN_PRIVILEGES { pub PrivilegeCount: u32, pub Privileges: [LUID_AND_ATTRIBUTES; 1] }

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MEMORYSTATUSEX {
    pub dwLength: u32, pub dwMemoryLoad: u32,
    pub ullTotalPhys: u64, pub ullAvailPhys: u64,
    pub ullTotalPageFile: u64, pub ullAvailPageFile: u64,
    pub ullTotalVirtual: u64, pub ullAvailVirtual: u64,
    pub ullAvailExtendedVirtual: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PROCESS_MEMORY_COUNTERS {
    pub cb: u32, pub PageFaultCount: u32,
    pub PeakWorkingSetSize: usize, pub WorkingSetSize: usize,
    pub QuotaPeakPagedPoolUsage: usize, pub QuotaPagedPoolUsage: usize,
    pub QuotaPeakNonPagedPoolUsage: usize, pub QuotaNonPagedPoolUsage: usize,
    pub PagefileUsage: usize, pub PeakPagefileUsage: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PERFORMANCE_INFORMATION {
    pub cb: u32,
    pub CommitTotal: usize, pub CommitLimit: usize, pub CommitPeak: usize,
    pub PhysicalTotal: usize, pub PhysicalAvailable: usize, pub SystemCache: usize,
    pub KernelTotal: usize, pub KernelPaged: usize, pub KernelNonpaged: usize,
    pub PageSize: usize, pub HandleCount: u32, pub ProcessCount: u32, pub ThreadCount: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SYSTEMTIME {
    pub wYear: u16, pub wMonth: u16, pub wDayOfWeek: u16, pub wDay: u16,
    pub wHour: u16, pub wMinute: u16, pub wSecond: u16, pub wMilliseconds: u16,
}

pub fn to_wide<S: AsRef<std::ffi::OsStr>>(s: S) -> Vec<u16> {
    let mut v: Vec<u16> = s.as_ref().encode_wide().collect();
    v.push(0);
    v
}

pub unsafe fn from_wide_ptr(p: *const u16) -> String {
    if p.is_null() { return String::new(); }
    let mut n = 0usize;
    while *p.add(n) != 0 { n += 1; }
    String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
}

pub fn now_string() -> String {
    unsafe {
        let mut st: SYSTEMTIME = std::mem::zeroed();
        GetLocalTime(&mut st);
        format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond)
    }
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetLastError() -> u32;
    pub fn GetLocalTime(lpSystemTime: *mut SYSTEMTIME);
    pub fn GetProcAddress(hModule: isize, lpProcName: *const i8) -> Option<unsafe extern "system" fn(u32, *mut c_void, u32) -> i32>;
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> isize;
    pub fn LoadLibraryW(lpFileName: *const u16) -> isize;
    pub fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> isize;
    pub fn GetPriorityClass(hProcess: isize) -> u32;
    pub fn CloseHandle(hObject: isize) -> i32;
    pub fn QueryFullProcessImageNameW(hProcess: isize, dwFlags: u32, lpExeName: *mut u16, lpdwSize: *mut u32) -> i32;
    pub fn OpenProcessToken(hProcess: isize, dwDesiredAccess: u32, phToken: *mut isize) -> i32;
    pub fn Sleep(dwMilliseconds: u32);
    pub fn GetTickCount64() -> u64;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn LookupPrivilegeValueW(lpSystemName: *const u16, lpName: *const u16, lpLuid: *mut LUID) -> i32;
    pub fn AdjustTokenPrivileges(hToken: isize, bDisableAllPrivileges: i32, newState: *const TOKEN_PRIVILEGES, dwBufferLength: u32, previousState: *mut TOKEN_PRIVILEGES, pdwReturnLength: *mut u32) -> i32;
    pub fn RegOpenKeyExW(hKey: isize, lpSubKey: *const u16, ulOptions: u32, samDesired: u32, phkResult: *mut isize) -> i32;
    pub fn RegCreateKeyExW(hKey: isize, lpSubKey: *const u16, reserved: u32, lpClass: *const u16, dwOptions: u32, samDesired: u32, lpSecurityAttributes: *mut c_void, phkResult: *mut isize, lpdwDisposition: *mut u32) -> i32;
    pub fn RegSetValueExW(hKey: isize, lpValueName: *const u16, reserved: u32, dwType: u32, lpData: *const u8, cbData: u32) -> i32;
    pub fn RegQueryValueExW(hKey: isize, lpValueName: *const u16, lpReserved: *mut u32, lpType: *mut u32, lpData: *mut u8, lpcbData: *mut u32) -> i32;
    pub fn RegDeleteValueW(hKey: isize, lpValueName: *const u16) -> i32;
    pub fn RegCloseKey(hKey: isize) -> i32;
}

#[link(name = "psapi")]
extern "system" {
    pub fn EnumProcesses(lpProcessIds: *mut u32, cb: u32, lpcbNeeded: *mut u32) -> i32;
    pub fn GetProcessMemoryInfo(hProcess: isize, ppsmemCounters: *mut PROCESS_MEMORY_COUNTERS, cb: u32) -> i32;
    pub fn GetPerformanceInfo(pPerformanceInformation: *mut PERFORMANCE_INFORMATION, cb: u32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub fn IsUserAnAdmin() -> i32;
    pub fn ShellExecuteW(hwnd: isize, operation: *const u16, file: *const u16,
        parameters: *const u16, directory: *const u16, show: i32) -> isize;
}

/// Re-launches the current executable through UAC with the supplied arguments.
/// Returns false only when the shell refused to start the elevated copy.
pub fn elevate_current(args: &[String]) -> bool {
    if unsafe { IsUserAnAdmin() } != 0 { return true; }
    let Ok(exe) = std::env::current_exe() else { return false; };
    let file = exe.to_string_lossy().into_owned();
    let params = args.iter().map(|a| {
        if a.contains(' ') || a.contains('"') {
            format!("\"{}\"", a.replace('"', "\\\""))
        } else { a.clone() }
    }).collect::<Vec<_>>().join(" ");
    let op = to_wide("runas");
    let f = to_wide(file);
    let p = to_wide(params);
    let par = if args.is_empty() { std::ptr::null() } else { p.as_ptr() };
    unsafe { ShellExecuteW(0, op.as_ptr(), f.as_ptr(), par, std::ptr::null(), 1) > 32 }
}
