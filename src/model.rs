use crate::win;

#[derive(Clone, Debug, PartialEq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub working_set_kb: u64,
    pub private_kb: u64,
    pub pagefile_kb: u64,
    pub faults: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MemorySnapshot {
    pub captured_at: String,
    pub total_phys_kb: u64,
    pub avail_phys_kb: u64,
    pub load_percent: u32,
    pub commit_total_kb: u64,
    pub commit_limit_kb: u64,
    pub system_cache_kb: u64,
    pub process_count: u32,
    pub handle_count: u32,
    pub thread_count: u32,
    pub processes: Vec<ProcessInfo>,
}

impl MemorySnapshot {
    pub fn empty() -> Self {
        Self { captured_at: win::now_string(), total_phys_kb: 0, avail_phys_kb: 0,
            load_percent: 0, commit_total_kb: 0, commit_limit_kb: 0, system_cache_kb: 0,
            process_count: 0, handle_count: 0, thread_count: 0, processes: Vec::new() }
    }

    pub fn used_phys_kb(&self) -> u64 { self.total_phys_kb.saturating_sub(self.avail_phys_kb) }
    pub fn total_kb(&self) -> String { format_kb(self.total_phys_kb) }

    pub fn find(&self, pattern: &str) -> Vec<&ProcessInfo> {
        let p = pattern.to_lowercase();
        self.processes.iter().filter(|x| x.name.to_lowercase().contains(&p) || x.pid.to_string() == pattern).collect()
    }

    pub fn to_json(&self) -> String {
        let mut out = String::from("{\n  \"captured_at\": \"");
        out.push_str(&json_escape(&self.captured_at));
        out.push_str(&format!("\",\n  \"total_phys_kb\": {},\n  \"avail_phys_kb\": {},\n  \"load_percent\": {},\n  \"commit_total_kb\": {},\n  \"commit_limit_kb\": {},\n  \"system_cache_kb\": {},\n  \"process_count\": {},\n  \"handle_count\": {},\n  \"thread_count\": {},\n  \"processes\": [",
            self.total_phys_kb, self.avail_phys_kb, self.load_percent, self.commit_total_kb,
            self.commit_limit_kb, self.system_cache_kb, self.process_count, self.handle_count, self.thread_count));
        for (i, p) in self.processes.iter().enumerate() {
            if i > 0 { out.push(','); }
            out.push_str(&format!("\n    {{\"pid\":{},\"name\":\"", p.pid));
            out.push_str(&json_escape(&p.name));
            out.push_str(&format!("\",\"working_set_kb\":{},\"private_kb\":{},\"pagefile_kb\":{},\"faults\":{}}}",
                p.working_set_kb, p.private_kb, p.pagefile_kb, p.faults));
        }
        out.push_str("\n  ]\n}\n");
        out
    }
}

pub fn format_kb(kb: u64) -> String {
    if kb >= 1024 * 1024 { format!("{:.2} GB", kb as f64 / 1024.0 / 1024.0) }
    else if kb >= 1024 { format!("{:.1} MB", kb as f64 / 1024.0) }
    else { format!("{} KB", kb) }
}

pub fn json_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 32 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}
