use crate::model::{MemorySnapshot, ProcessInfo};
use crate::win::*;

#[link(name = "kernel32")]
extern "system" { fn GlobalMemoryStatusEx(lpBuffer: *mut MEMORYSTATUSEX) -> i32; }

pub fn collect() -> Result<MemorySnapshot, String> {
    unsafe {
        let mut mem: MEMORYSTATUSEX = std::mem::zeroed();
        mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut mem) == 0 { return Err(format!("GlobalMemoryStatusEx failed: {}", GetLastError())); }
        let mut perf: PERFORMANCE_INFORMATION = std::mem::zeroed();
        perf.cb = std::mem::size_of::<PERFORMANCE_INFORMATION>() as u32;
        let has_perf = GetPerformanceInfo(&mut perf, perf.cb) != 0;
        let mut ids = vec![0u32; 8192];
        let mut needed = 0u32;
        if EnumProcesses(ids.as_mut_ptr(), (ids.len() * 4) as u32, &mut needed) == 0 {
            return Err(format!("EnumProcesses failed: {}", GetLastError()));
        }
        let count = (needed as usize / 4).min(ids.len());
        let mut processes = Vec::new();
        for &pid in &ids[..count] {
            if pid == 0 { continue; }
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid);
            if h == 0 || h == -1 { continue; }
            let mut name = vec![0u16; 512];
            let mut sz = 512u32;
            let name = if QueryFullProcessImageNameW(h, 0, name.as_mut_ptr(), &mut sz) != 0 {
                let full = from_wide_ptr(name.as_ptr());
                full.rsplit('\\').next().unwrap_or(&full).to_string()
            } else { format!("pid-{}", pid) };
            let mut pmc: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
            pmc.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            if GetProcessMemoryInfo(h, &mut pmc, pmc.cb) != 0 {
                processes.push(ProcessInfo {
                    pid, name,
                    working_set_kb: (pmc.WorkingSetSize / 1024) as u64,
                    private_kb: (pmc.PagefileUsage / 1024) as u64,
                    pagefile_kb: (pmc.PeakPagefileUsage / 1024) as u64,
                    faults: pmc.PageFaultCount,
                });
            }
            CloseHandle(h);
        }
        processes.sort_by(|a, b| b.working_set_kb.cmp(&a.working_set_kb));
        Ok(MemorySnapshot {
            captured_at: now_string(),
            total_phys_kb: mem.ullTotalPhys / 1024,
            avail_phys_kb: mem.ullAvailPhys / 1024,
            load_percent: mem.dwMemoryLoad,
            commit_total_kb: if has_perf { perf.CommitTotal as u64 * perf.PageSize as u64 / 1024 } else { (mem.ullTotalPageFile - mem.ullAvailPageFile) / 1024 },
            commit_limit_kb: if has_perf { perf.CommitLimit as u64 * perf.PageSize as u64 / 1024 } else { mem.ullTotalPageFile / 1024 },
            system_cache_kb: if has_perf { perf.SystemCache as u64 * perf.PageSize as u64 / 1024 } else { 0 },
            process_count: if has_perf { perf.ProcessCount } else { count as u32 },
            handle_count: if has_perf { perf.HandleCount } else { 0 },
            thread_count: if has_perf { perf.ThreadCount } else { 0 },
            processes,
        })
    }
}
