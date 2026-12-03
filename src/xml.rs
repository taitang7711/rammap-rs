use crate::model::{MemorySnapshot, ProcessInfo};

pub fn escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"), '<' => o.push_str("&lt;"), '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"), '\'' => o.push_str("&apos;"), c => o.push(c),
        }
    }
    o
}

pub fn unescape(s: &str) -> String {
    s.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">")
        .replace("&quot;", "\"").replace("&apos;", "'")
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{}=", name);
    let mut rest = tag;
    while let Some(i) = rest.find(&needle) {
        let after = &rest[i + needle.len()..];
        if let Some(q) = after.chars().next() {
            if q == '"' || q == '\'' {
                if let Some(end) = after[1..].find(q) {
                    return Some(unescape(&after[1..1 + end]));
                }
            }
        }
        rest = after;
    }
    None
}

pub fn save(s: &MemorySnapshot, path: &str) -> Result<(), String> {
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<RamMapRsSnapshot Version=\"1.0\" CapturedAt=\"");
    x.push_str(&escape(&s.captured_at));
    x.push_str(&format!("\" TotalPhys=\"{}\" AvailPhys=\"{}\" Load=\"{}\" CommitTotal=\"{}\" CommitLimit=\"{}\" SystemCache=\"{}\" ProcessCount=\"{}\" HandleCount=\"{}\" ThreadCount=\"{}\">\n  <ProcessList>\n",
        s.total_phys_kb, s.avail_phys_kb, s.load_percent, s.commit_total_kb, s.commit_limit_kb,
        s.system_cache_kb, s.process_count, s.handle_count, s.thread_count));
    for p in &s.processes {
        x.push_str(&format!("    <Process Id=\"{}\" Name=\"{}\" WorkingSet=\"{}\" Private=\"{}\" Pagefile=\"{}\" Faults=\"{}\" />\n",
            p.pid, escape(&p.name), p.working_set_kb, p.private_kb, p.pagefile_kb, p.faults));
    }
    x.push_str("  </ProcessList>\n  <ListCounts>\n");
    x.push_str(&format!("    <Count Name=\"Processes\" Value=\"{}\" />\n", s.processes.len()));
    x.push_str("  </ListCounts>\n</RamMapRsSnapshot>\n");
    std::fs::write(path, x.as_bytes()).map_err(|e| e.to_string())
}

pub fn load(path: &str) -> Result<MemorySnapshot, String> {
    let x = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut s = MemorySnapshot::empty();
    if let Some(i) = x.find("<RamMapRsSnapshot") {
        if let Some(end) = x[i..].find('>') {
            let tag = &x[i..i + end + 1];
            macro_rules! num { ($n:expr) => { attr(tag, $n).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0) } }
            s.captured_at = attr(tag, "CapturedAt").unwrap_or_default();
            s.total_phys_kb = num!("TotalPhys");
            s.avail_phys_kb = num!("AvailPhys");
            s.load_percent = num!("Load") as u32;
            s.commit_total_kb = num!("CommitTotal");
            s.commit_limit_kb = num!("CommitLimit");
            s.system_cache_kb = num!("SystemCache");
            s.process_count = num!("ProcessCount") as u32;
            s.handle_count = num!("HandleCount") as u32;
            s.thread_count = num!("ThreadCount") as u32;
        }
    }
    let mut rest = x.as_str();
    while let Some(i) = rest.find("<Process ") {
        let after = &rest[i..];
        if let Some(end) = after.find("/>") {
            let tag = &after[..end + 2];
            macro_rules! num { ($n:expr) => { attr(tag, $n).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0) } }
            s.processes.push(ProcessInfo {
                pid: num!("Id") as u32,
                name: attr(tag, "Name").unwrap_or_default(),
                working_set_kb: num!("WorkingSet"),
                private_kb: num!("Private"),
                pagefile_kb: num!("Pagefile"),
                faults: num!("Faults") as u32,
            });
            rest = &after[end + 2..];
        } else { break; }
    }
    Ok(s)
}
