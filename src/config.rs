use crate::win::*;
use std::os::windows::process::CommandExt;
use std::process::{Command, Output};

pub const SETTINGS_KEY: &str = "Software\\RamMapRs";
pub const COLORS_KEY: &str = "Software\\RamMapRs\\ColorMap";
pub const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
pub const RUN_VALUE: &str = "RamMapRs";
/// Logon task created with /RL HIGHEST: starts elevated without a UAC prompt.
pub const AUTORUN_TASK: &str = "RamMapRs-Startup";
/// Scratch task name used by the automated tests; never touches the real one.
pub const AUTORUN_TEST_TASK: &str = "RamMapRs-Autorun-Test";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const EMPTY_SCHEDULE_KEY: &str = "EmptySchedule";
pub const EMPTY_INTERVAL_KEY: &str = "EmptyIntervalSec";
pub const EMPTY_KEYS_KEY: &str = "EmptyKeys";
pub const DEFAULT_EMPTY_INTERVAL_SEC: u32 = 1800;
pub const DEFAULT_EMPTY_KEYS: &str = "et";
pub const EMPTY_KEY_CHOICES: [&str; 4] = ["ew", "em", "et", "e0"];

fn open(key: &str, write: bool) -> Result<isize, String> {
    unsafe {
        let mut h = 0isize;
        let w = to_wide(key);
        let r = RegOpenKeyExW(HKEY_CURRENT_USER, w.as_ptr(), 0, if write { KEY_WRITE } else { KEY_READ }, &mut h);
        if r != 0 { return Err(format!("RegOpenKeyExW({}) = {}", key, r)); }
        Ok(h)
    }
}

fn create(key: &str) -> Result<isize, String> {
    unsafe {
        let mut h = 0isize;
        let w = to_wide(key);
        let r = RegCreateKeyExW(HKEY_CURRENT_USER, w.as_ptr(), 0, std::ptr::null(), 0, KEY_WRITE,
            std::ptr::null_mut(), &mut h, std::ptr::null_mut());
        if r != 0 { return Err(format!("RegCreateKeyExW({}) = {}", key, r)); }
        Ok(h)
    }
}

pub fn set_dword(key: &str, name: &str, value: u32) -> Result<(), String> {
    unsafe {
        let h = create(key)?;
        let n = to_wide(name);
        let r = RegSetValueExW(h, n.as_ptr(), 0, REG_DWORD, &value as *const u32 as *const u8, 4);
        RegCloseKey(h);
        if r != 0 { Err(format!("RegSetValueExW({}) = {}", name, r)) } else { Ok(()) }
    }
}

pub fn get_dword(key: &str, name: &str) -> Result<u32, String> {
    unsafe {
        let h = open(key, false)?;
        let n = to_wide(name);
        let mut ty = 0u32; let mut v = 0u32; let mut sz = 4u32;
        let r = RegQueryValueExW(h, n.as_ptr(), std::ptr::null_mut(), &mut ty, &mut v as *mut u32 as *mut u8, &mut sz);
        RegCloseKey(h);
        if r != 0 { Err(format!("RegQueryValueExW({}) = {}", name, r)) } else { Ok(v) }
    }
}

pub fn set_string(key: &str, name: &str, value: &str) -> Result<(), String> {
    unsafe {
        let h = create(key)?;
        let n = to_wide(name); let v = to_wide(value);
        let r = RegSetValueExW(h, n.as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, (v.len() * 2) as u32);
        RegCloseKey(h);
        if r != 0 { Err(format!("RegSetValueExW({}) = {}", name, r)) } else { Ok(()) }
    }
}

pub fn get_string(key: &str, name: &str) -> Result<String, String> {
    unsafe {
        let h = open(key, false)?;
        let n = to_wide(name);
        let mut ty = 0u32; let mut sz = 0u32;
        let r = RegQueryValueExW(h, n.as_ptr(), std::ptr::null_mut(), &mut ty, std::ptr::null_mut(), &mut sz);
        if r != 0 { RegCloseKey(h); return Err(format!("RegQueryValueExW({}) = {}", name, r)); }
        let mut buf = vec![0u16; (sz as usize / 2) + 2];
        let r = RegQueryValueExW(h, n.as_ptr(), std::ptr::null_mut(), &mut ty, buf.as_mut_ptr() as *mut u8, &mut sz);
        RegCloseKey(h);
        if r != 0 { return Err(format!("RegQueryValueExW({}) data = {}", name, r)); }
        Ok(from_wide_ptr(buf.as_ptr()))
    }
}

pub fn delete_value(key: &str, name: &str) -> Result<(), String> {
    unsafe {
        let h = open(key, true)?;
        let n = to_wide(name);
        let r = RegDeleteValueW(h, n.as_ptr());
        RegCloseKey(h);
        if r != 0 && r != 2 { Err(format!("RegDeleteValueW({}) = {}", name, r)) } else { Ok(()) }
    }
}

/// Command line stored in the logon task. `--minimized` hides the window to the tray.
pub fn autorun_command(exe: &str, minimized: bool) -> String {
    if minimized { format!("\"{}\" --minimized", exe) } else { format!("\"{}\"", exe) }
}

fn schtasks(args: &[&str]) -> Result<Output, String> {
    Command::new("schtasks.exe")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("schtasks launch failed: {}", e))
}

fn output_text(out: &Output) -> String {
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    s.trim().to_string()
}

/// Creates (or replaces) a logon task that runs the app with the highest
/// privileges. `/RL HIGHEST` requires the calling process to be elevated;
/// the GUI manifest requests that token at launch.
pub fn create_autorun_task(task: &str, exe: &str, minimized: bool) -> Result<String, String> {
    let tr = autorun_command(exe, minimized);
    let out = schtasks(&[
        "/Create", "/TN", task, "/TR", tr.as_str(),
        "/SC", "ONLOGON", "/RL", "HIGHEST", "/F",
    ])?;
    if !out.status.success() {
        return Err(format!("schtasks /Create failed: {}", output_text(&out)));
    }
    Ok(tr)
}

pub fn delete_autorun_task(task: &str) -> Result<(), String> {
    let out = schtasks(&["/Delete", "/TN", task, "/F"])?;
    if out.status.success() || out.status.code() == Some(1) {
        // schtasks returns 1 when the task is already absent.
        Ok(())
    } else {
        Err(format!("schtasks /Delete failed: {}", output_text(&out)))
    }
}

pub fn autorun_task_exists(task: &str) -> bool {
    match schtasks(&["/Query", "/TN", task, "/FO", "CSV", "/NH"]) {
        Ok(out) => out.status.success()
            && String::from_utf8_lossy(&out.stdout).contains(task),
        Err(_) => false,
    }
}

pub fn enable_autorun(exe: &str, minimized: bool) -> Result<String, String> {
    let cmd = create_autorun_task(AUTORUN_TASK, exe, minimized)?;
    // Upgrade legacy installs: one elevated task replaces the old Run entry.
    let _ = delete_value(RUN_KEY, RUN_VALUE);
    set_dword(SETTINGS_KEY, "Autorun", 1)?;
    set_dword(SETTINGS_KEY, "AutorunMode", 2)?; // 2 = Task Scheduler / HIGHEST
    Ok(cmd)
}

pub fn disable_autorun() -> Result<(), String> {
    let removed = delete_autorun_task(AUTORUN_TASK);
    let _ = delete_value(RUN_KEY, RUN_VALUE);
    set_dword(SETTINGS_KEY, "Autorun", 0)?;
    set_dword(SETTINGS_KEY, "AutorunMode", 0)?;
    removed
}

pub fn autorun_status() -> String {
    if autorun_task_exists(AUTORUN_TASK) {
        format!("Task Scheduler: {} (highest privileges)", AUTORUN_TASK)
    } else {
        match get_string(RUN_KEY, RUN_VALUE) {
            Ok(v) => format!("legacy HKCU Run (not elevated): {}", v),
            Err(_) => "(disabled)".to_string(),
        }
    }
}

/// Scheduled empty is on by default, every 30 minutes, purging the standby list.
pub fn empty_schedule_enabled() -> bool {
    get_dword(SETTINGS_KEY, EMPTY_SCHEDULE_KEY).unwrap_or(1) != 0
}

pub fn empty_interval_sec() -> u64 {
    get_dword(SETTINGS_KEY, EMPTY_INTERVAL_KEY)
        .unwrap_or(DEFAULT_EMPTY_INTERVAL_SEC) as u64
}

pub fn empty_keys() -> String {
    let raw = get_string(SETTINGS_KEY, EMPTY_KEYS_KEY)
        .unwrap_or_else(|_| DEFAULT_EMPTY_KEYS.to_string());
    let mut out: Vec<&str> = Vec::new();
    for k in raw.split(',').map(str::trim) {
        if EMPTY_KEY_CHOICES.contains(&k) && !out.contains(&k) {
            out.push(k);
        }
    }
    if out.is_empty() { out.push(DEFAULT_EMPTY_KEYS); }
    out.join(",")
}

pub fn set_empty_keys(keys: &str) -> Result<String, String> {
    let mut out: Vec<&str> = Vec::new();
    for k in keys.split(',').map(str::trim) {
        if EMPTY_KEY_CHOICES.contains(&k) && !out.contains(&k) {
            out.push(k);
        }
    }
    if out.is_empty() { out.push(DEFAULT_EMPTY_KEYS); }
    let value = out.join(",");
    set_string(SETTINGS_KEY, EMPTY_KEYS_KEY, &value)?;
    Ok(value)
}

pub fn toggle_empty_key(key: &str) -> Result<String, String> {
    if !EMPTY_KEY_CHOICES.contains(&key) {
        return Err(format!("unknown empty key: {}", key));
    }
    let current = empty_keys();
    let mut list: Vec<&str> = current.split(',').collect();
    if let Some(i) = list.iter().position(|k| *k == key) {
        list.remove(i);
    } else {
        list.push(key);
    }
    if list.is_empty() { list.push(key); }
    set_empty_keys(&list.join(","))
}

pub fn default_colors() -> [(&'static str, &'static str); 4] {
    [("Active", "F2C14E"), ("Standby", "7AA7E9"), ("Modified", "E07B7B"), ("Free", "D6D6D6")]
}

pub fn write_default_colors() -> Result<(), String> {
    for (n, v) in default_colors() { set_string(COLORS_KEY, n, v)?; }
    Ok(())
}
