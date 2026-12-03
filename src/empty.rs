use crate::win::{to_wide, GetProcAddress, GetLastError, GetModuleHandleW, OpenProcessToken,
    LookupPrivilegeValueW, AdjustTokenPrivileges, CloseHandle, TOKEN_PRIVILEGES,
    LUID_AND_ATTRIBUTES, TOKEN_QUERY, TOKEN_ADJUST_PRIVILEGES, SE_PRIVILEGE_ENABLED};

pub const SYSTEM_MEMORY_LIST_INFORMATION: u32 = 80;
pub const MEMORY_EMPTY_WORKING_SETS: u32 = 2;
pub const MEMORY_FLUSH_MODIFIED_LIST: u32 = 3;
pub const MEMORY_PURGE_STANDBY_LIST: u32 = 4;
pub const MEMORY_PURGE_LOW_PRIORITY_STANDBY_LIST: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmptyCommand { pub key: &'static str, pub label: &'static str, pub code: u32 }

pub const COMMANDS: [EmptyCommand; 4] = [
    EmptyCommand { key: "ew", label: "Empty Working Sets", code: MEMORY_EMPTY_WORKING_SETS },
    EmptyCommand { key: "em", label: "Flush Modified Page List", code: MEMORY_FLUSH_MODIFIED_LIST },
    EmptyCommand { key: "et", label: "Purge Standby List", code: MEMORY_PURGE_STANDBY_LIST },
    EmptyCommand { key: "e0", label: "Purge Priority 0 Standby List", code: MEMORY_PURGE_LOW_PRIORITY_STANDBY_LIST },
];

pub fn find(key: &str) -> Option<EmptyCommand> { COMMANDS.iter().find(|c| c.key == key).copied() }

pub fn enable_privilege(name: &str) -> Result<(), String> {
    unsafe {
        let mut token = 0isize;
        // GetCurrentProcess() pseudohandle == -1
        if OpenProcessToken(-1, TOKEN_QUERY | TOKEN_ADJUST_PRIVILEGES, &mut token) == 0 {
            return Err(format!("OpenProcessToken failed: {}", GetLastError()));
        }
        let w = to_wide(name);
        let mut luid = std::mem::zeroed();
        if LookupPrivilegeValueW(std::ptr::null(), w.as_ptr(), &mut luid) == 0 {
            CloseHandle(token);
            return Err(format!("LookupPrivilegeValueW({}) failed: {}", name, GetLastError()));
        }
        let tp = TOKEN_PRIVILEGES { PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }] };
        let ok = AdjustTokenPrivileges(token, 0, &tp, std::mem::size_of::<TOKEN_PRIVILEGES>() as u32,
            std::ptr::null_mut(), std::ptr::null_mut());
        let err = GetLastError();
        CloseHandle(token);
        if ok == 0 || err == 1300 { return Err(format!("AdjustTokenPrivileges({}) failed: {}", name, err)); }
        Ok(())
    }
}

pub fn execute(cmd: EmptyCommand, dry_run: bool) -> Result<i32, String> {
    if dry_run { return Ok(0); }
    enable_privilege("SeProfileSingleProcessPrivilege")?;
    unsafe {
        let ntdll = to_wide("ntdll.dll");
        let module = GetModuleHandleW(ntdll.as_ptr());
        let proc = GetProcAddress(module, b"NtSetSystemInformation\0".as_ptr() as *const i8)
            .ok_or_else(|| "NtSetSystemInformation not found".to_string())?;
        let mut code = cmd.code;
        let status = proc(SYSTEM_MEMORY_LIST_INFORMATION, &mut code as *mut u32 as *mut std::ffi::c_void,
            std::mem::size_of::<u32>() as u32);
        Ok(status)
    }
}
