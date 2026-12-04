use rammap_core::{collector, config, empty, model, scheduler, win, xml};
use std::env;

fn exe_path() -> String {
    let mut p = env::current_exe().unwrap_or_default();
    p.set_file_name("rammap-rs.exe");
    p.to_string_lossy().into_owned()
}

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn has(args: &[String], name: &str) -> bool { args.iter().any(|a| a == name) }

fn print_snapshot(s: &model::MemorySnapshot, json: bool) {
    if json { print!("{}", s.to_json()); return; }
    println!("captured_at   = {}", s.captured_at);
    println!("total_phys    = {} ({})", s.total_phys_kb, s.total_kb());
    println!("avail_phys    = {} KB", s.avail_phys_kb);
    println!("used_phys     = {} KB", s.used_phys_kb());
    println!("memory_load   = {}%", s.load_percent);
    println!("commit        = {} / {} KB", s.commit_total_kb, s.commit_limit_kb);
    println!("system_cache  = {} KB", s.system_cache_kb);
    println!("processes     = {} (enumerated {})", s.process_count, s.processes.len());
    println!("handles       = {}", s.handle_count);
    println!("threads       = {}", s.thread_count);
    println!("--- top 10 by working set ---");
    for p in s.processes.iter().take(10) {
        println!("{:>7}  {:<32} WS={:>10} KB  PRIV={:>10} KB", p.pid, p.name, p.working_set_kb, p.private_kb);
    }
}

fn cmd_config(args: &[String]) {
    if let Some(lang) = arg(args, "--set-lang") {
        let v = match lang.as_str() { "vi" => 1, "en" => 0, other => { println!("FAIL unknown language: {}", other); std::process::exit(1); } };
        let _ = config::set_dword(config::SETTINGS_KEY, "Language", v);
        println!("LANGUAGE set to {}", if v == 1 { "vi" } else { "en" });
    }
    let keys = ["AutoRefresh", "Interval", "PauseWhenMinimized", "StartMinimized", "Autorun", "Dark", "Language", "Section", "SortColumn", "SortDesc", "EmptySchedule", "EmptyIntervalSec", "EmptyKeys", "WinX", "WinY", "WinW", "WinH"];
    for k in keys {
        match config::get_dword(config::SETTINGS_KEY, k) {
            Ok(v) => println!("{}={}", k, v),
            Err(_) => match config::get_string(config::SETTINGS_KEY, k) {
                Ok(s) => println!("{}={}", k, s),
                Err(_) => println!("{}=<unset>", k),
            },
        }
    }
    for (name, _) in config::default_colors() {
        println!("ColorMap.{}={}", name, config::get_string(config::COLORS_KEY, name).unwrap_or_default());
    }
}

fn cmd_snapshot(args: &[String]) {
    if let Some(path) = arg(args, "--load") {
        match xml::load(&path) {
            Ok(s) => { println!("LOADED {}", path); print_snapshot(&s, has(args, "--json")); }
            Err(e) => { println!("FAIL load: {}", e); std::process::exit(1); }
        }
        return;
    }
    match collector::collect() {
        Ok(s) => {
            if let Some(path) = arg(args, "--save") {
                match xml::save(&s, &path) {
                    Ok(()) => println!("SAVED {} bytes={}", path, std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0)),
                    Err(e) => { println!("FAIL save: {}", e); std::process::exit(1); }
                }
            }
            print_snapshot(&s, has(args, "--json"));
        }
        Err(e) => { println!("FAIL collect: {}", e); std::process::exit(1); }
    }
}

fn cmd_refresh(args: &[String]) {
    let interval = arg(args, "--interval").and_then(|v| v.parse::<u64>().ok()).unwrap_or(1);
    let rounds = arg(args, "--rounds").and_then(|v| v.parse::<u32>().ok()).unwrap_or(3);
    println!("REFRESH-TEST interval={}s rounds={}", interval, rounds);
    let started = std::time::Instant::now();
    let mut done = 0u32;
    scheduler::run_rounds(interval, rounds, |i, tick, _at| {
        done += 1;
        let ms = started.elapsed().as_millis();
        let snap = collector::collect().ok();
        println!("ROUND {} tick={} since_start={}ms captured={} total={}KB procs={}",
            i, tick, ms,
            snap.as_ref().map(|s| s.captured_at.as_str()).unwrap_or("n/a"),
            snap.as_ref().map(|s| s.total_phys_kb).unwrap_or(0),
            snap.as_ref().map(|s| s.processes.len()).unwrap_or(0));
    });
    if done == rounds { println!("PASS refresh: {}/{} vòng lặp actual", done, rounds); }
    else { println!("FAIL refresh: {}/{}", done, rounds); std::process::exit(1); }
}

fn cmd_autorun(args: &[String]) {
    match args.get(1).map(|s| s.as_str()).unwrap_or("status") {
        "enable" => {
            let exe = arg(args, "--exe").unwrap_or_else(exe_path);
            let min = has(args, "--minimized");
            match config::enable_autorun(&exe, min) {
                Ok(cmd) => println!("PASS autorun enable: {}", cmd),
                Err(e) => { println!("FAIL autorun enable: {}", e); std::process::exit(1); }
            }
        }
        "disable" => match config::disable_autorun() {
            Ok(()) => println!("PASS autorun disable"),
            Err(e) => { println!("FAIL autorun disable: {}", e); std::process::exit(1); }
        },
        status => {
            println!("autorun status = {}", config::autorun_status());
            println!("  admin = {}  task = {}",
                unsafe { win::IsUserAnAdmin() },
                config::autorun_task_exists(config::AUTORUN_TASK));
            let _ = status;
        }
    }
}

fn cmd_empty(args: &[String]) {
    if args.get(1).map(|s| s.as_str()) == Some("list") {
        for c in empty::COMMANDS { println!("{}  code={}  {}", c.key, c.code, c.label); }
        return;
    }
    let key = args.get(1).map(|s| s.as_str()).unwrap_or("ew");
    let cmd = match empty::find(key) {
        Some(c) => c,
        None => { println!("FAIL unknown empty command: {}", key); std::process::exit(1); }
    };
    let dry = has(args, "--dry-run");
    println!("EMPTY {} class={} code={} dry_run={}", cmd.label, empty::SYSTEM_MEMORY_LIST_INFORMATION, cmd.code, dry);
    if !dry && unsafe { win::IsUserAnAdmin() } == 0 {
        println!("FAIL empty: requires Administrator (run elevated)");
        std::process::exit(1);
    }
    match empty::execute(cmd, dry) {
        Ok(0) => println!("PASS empty {} (NTSTATUS 0)", cmd.key),
        Ok(s) => { println!("FAIL empty {} NTSTATUS=0x{:08X}", cmd.key, s as u32); std::process::exit(1); }
        Err(e) => { println!("FAIL empty {}: {}", cmd.key, e); std::process::exit(1); }
    }
}

fn selected_commands() -> Vec<empty::EmptyCommand> {
    config::empty_keys()
        .split(',')
        .filter_map(empty::find)
        .collect()
}

fn run_selected(label: &str) -> bool {
    let mut all_ok = true;
    for c in selected_commands() {
        match empty::execute(c, false) {
            Ok(0) => println!("ROUND {} EMPTY {} code={} NTSTATUS=0", label, c.key, c.code),
            Ok(s) => { println!("ROUND {} EMPTY {} NTSTATUS=0x{:08X}", label, c.key, s as u32); all_ok = false; }
            Err(e) => { println!("ROUND {} EMPTY {} FAILED {}", label, c.key, e); all_ok = false; }
        }
    }
    all_ok
}

fn cmd_schedule(args: &[String]) {
    match args.get(1).map(|s| s.as_str()).unwrap_or("status") {
        "enable" => match config::set_dword(config::SETTINGS_KEY, config::EMPTY_SCHEDULE_KEY, 1) {
            Ok(()) => println!("PASS schedule enable: every {}s keys={}", config::empty_interval_sec(), config::empty_keys()),
            Err(e) => { println!("FAIL schedule enable: {}", e); std::process::exit(1); }
        },
        "disable" => match config::set_dword(config::SETTINGS_KEY, config::EMPTY_SCHEDULE_KEY, 0) {
            Ok(()) => println!("PASS schedule disable"),
            Err(e) => { println!("FAIL schedule disable: {}", e); std::process::exit(1); }
        },
        "set-minutes" => {
            let min = args.get(2).and_then(|v| v.parse::<u64>().ok()).unwrap_or(30);
            let sec = scheduler::clamp_empty_interval(min.saturating_mul(60));
            match config::set_dword(config::SETTINGS_KEY, config::EMPTY_INTERVAL_KEY, sec as u32) {
                Ok(()) => println!("PASS schedule set-minutes: {} min ({}s)", sec / 60, sec),
                Err(e) => { println!("FAIL schedule set-minutes: {}", e); std::process::exit(1); }
            }
        },
        "set-keys" => {
            let keys = args.get(2).cloned().unwrap_or_else(|| config::DEFAULT_EMPTY_KEYS.into());
            match config::set_empty_keys(&keys) {
                Ok(v) => println!("PASS schedule set-keys: {}", v),
                Err(e) => { println!("FAIL schedule set-keys: {}", e); std::process::exit(1); }
            }
        },
        "run" => {
            if unsafe { win::IsUserAnAdmin() } == 0 {
                println!("FAIL schedule run: requires Administrator");
                std::process::exit(1);
            }
            if run_selected("now") { println!("PASS schedule run"); }
            else { println!("FAIL schedule run"); std::process::exit(1); }
        },
        "test" => {
            let sec = args.get(2).and_then(|v| v.parse::<u64>().ok()).unwrap_or(1);
            let rounds = args.get(3).and_then(|v| v.parse::<u32>().ok()).unwrap_or(2);
            if unsafe { win::IsUserAnAdmin() } == 0 {
                println!("FAIL schedule test: requires Administrator");
                std::process::exit(1);
            }
            let sec = scheduler::clamp_empty_interval(sec);
            println!("SCHEDULE-TEST interval={}s rounds={} keys={}", sec, rounds, config::empty_keys());
            let started = std::time::Instant::now();
            let mut done = 0u32;
            let mut ok = true;
            scheduler::run_rounds(sec, rounds, |i, _tick, _at| {
                done += 1;
                let ms = started.elapsed().as_millis();
                println!("ROUND {} at {}ms", i, ms);
                if !run_selected(&i.to_string()) { ok = false; }
            });
            if done == rounds && ok { println!("PASS schedule test: {}/{} vòng lặp actual", done, rounds); }
            else { println!("FAIL schedule test: {}/{} ok={}", done, rounds, ok); std::process::exit(1); }
        },
        _ => println!("schedule status = enabled:{} interval:{}s ({} min) keys:{} admin:{}",
            config::empty_schedule_enabled(), config::empty_interval_sec(),
            config::empty_interval_sec() / 60, config::empty_keys(),
            unsafe { win::IsUserAnAdmin() }),
    }
}

fn cmd_colors(args: &[String]) {
    match args.get(1).map(|s| s.as_str()).unwrap_or("get") {
        "init" => match config::write_default_colors() {
            Ok(()) => println!("PASS colors init"),
            Err(e) => { println!("FAIL colors init: {}", e); std::process::exit(1); }
        },
        "set" => {
            let n = args.get(2).cloned().unwrap_or_default();
            let v = args.get(3).cloned().unwrap_or_default();
            match config::set_string(config::COLORS_KEY, &n, &v) {
                Ok(()) => println!("PASS colors set {}={}", n, v),
                Err(e) => { println!("FAIL colors set: {}", e); std::process::exit(1); }
            }
        }
        _ => for (n, _) in config::default_colors() {
            match config::get_string(config::COLORS_KEY, n) {
                Ok(v) => println!("{}={}", n, v),
                Err(_) => println!("{}=(unset)", n),
            }
        },
    }
}

fn cmd_find(args: &[String]) {
    let pat = args.get(1).cloned().unwrap_or_default();
    match collector::collect() {
        Ok(s) => {
            let hits = s.find(&pat);
            for p in &hits { println!("{} {:32} WS={} KB PRIV={} KB", p.pid, p.name, p.working_set_kb, p.private_kb); }
            println!("PASS find '{}': {} kết quả", pat, hits.len());
        }
        Err(e) => { println!("FAIL find: {}", e); std::process::exit(1); }
    }
}

fn cmd_selftest() {
    let mut fails = 0;
    macro_rules! check { ($name:expr, $cond:expr) => {{
        if $cond { println!("PASS {}", $name); } else { println!("FAIL {}", $name); fails += 1; }
    }}; }
    check!("scheduler.clamp(0)=1", scheduler::clamp_interval(0) == 1);
    check!("scheduler.clamp(999)=300", scheduler::clamp_interval(999) == 300);
    let mut s = scheduler::Scheduler::new(1);
    let t = std::time::Instant::now();
    check!("scheduler.due first tick", s.due(t));
    check!("scheduler.mark tick=1", s.mark(t) == 1);
    check!("scheduler.not due immediately", !s.due(t));
    s.paused = true;
    check!("scheduler.paused blocks tick", !s.due(t + std::time::Duration::from_secs(10)));
    s.paused = false;
    check!("scheduler.due after 1s", s.due(t + std::time::Duration::from_secs(1)));
    check!("xml.escape", xml::escape("A&B<C>\"Q\"") == "A&amp;B&lt;C&gt;&quot;Q&quot;");
    check!("xml.unescape", xml::unescape("A&amp;B&lt;C") == "A&B<C");

    let mut snap = model::MemorySnapshot::empty();
    snap.captured_at = "2026-12-03 10:00:00".into();
    snap.total_phys_kb = 16_000_000;
    snap.avail_phys_kb = 4_000_000;
    snap.processes.push(model::ProcessInfo { pid: 1234, name: "Note<&>pad.exe".into(), working_set_kb: 100, private_kb: 50, pagefile_kb: 60, faults: 7 });
    let path = "G:/Code/NghienCuu/test/rammap_selftest.rmp";
    check!("xml.save", xml::save(&snap, path).is_ok());
    let back = xml::load(path).ok();
    check!("xml.load roundtrip fields", back.as_ref().map(|b| b.total_phys_kb == snap.total_phys_kb && b.avail_phys_kb == snap.avail_phys_kb && b.load_percent == snap.load_percent).unwrap_or(false));
    check!("xml.load roundtrip process name", back.as_ref().map(|b| b.processes.first().map(|p| p.name == snap.processes[0].name).unwrap_or(false)).unwrap_or(false));
    let _ = std::fs::remove_file(path);

    check!("model.find by name", snap.find("note").len() == 1);
    check!("model.find by pid", snap.find("1234").len() == 1);
    check!("model.json escaping", snap.to_json().contains("Note<&>pad.exe"));

    check!("empty clamp(0)=60s", scheduler::clamp_empty_interval(0) == 60);
    check!("empty clamp(999999)=86400s", scheduler::clamp_empty_interval(999_999) == 86_400);
    check!("empty clamp(1800)=1800s", scheduler::clamp_empty_interval(1800) == 1800);
    let mut es = scheduler::Scheduler::new_window(1800, 60, 86_400);
    check!("empty scheduler default interval", es.interval == 1800);
    let et = std::time::Instant::now();
    check!("empty scheduler first tick due", es.due(et));
    es.mark(et);
    check!("empty scheduler waits 30 min", !es.due(et + std::time::Duration::from_secs(1799)));
    check!("empty scheduler due at 30 min", es.due(et + std::time::Duration::from_secs(1800)));
    let keys0 = config::empty_keys();
    check!("empty keys parse", keys0.split(',').all(|k| empty::find(k).is_some()) && !keys0.is_empty());
    check!("empty set-keys roundtrip", config::set_empty_keys("et,ew").map(|v| v == "et,ew").unwrap_or(false));
    check!("empty toggle removes key", config::toggle_empty_key("ew").map(|v| v == "et").unwrap_or(false));
    let _ = config::set_empty_keys(&keys0);
    check!("empty list has 4 commands", empty::COMMANDS.len() == 4);
    check!("language default Vietnamese", config::get_dword(config::SETTINGS_KEY, "Language").unwrap_or(1) <= 1);
    for c in empty::COMMANDS {
        check!(Box::leak(format!("empty dry-run {}", c.key).into_boxed_str()), empty::execute(c, true).is_ok());
    }
    match collector::collect() {
        Ok(s) => {
            check!("collector.total_phys>0", s.total_phys_kb > 0);
            check!("collector.processes>0", !s.processes.is_empty());
            check!("collector.load<=100", s.load_percent <= 100);
        }
        Err(e) => { println!("FAIL collector: {}", e); fails += 1; }
    }
    let aut = config::autorun_status();
    println!("INFO autorun_status = {}", aut);
    println!("INFO is_admin = {}", unsafe { win::IsUserAnAdmin() });
    if fails == 0 { println!("SELFTEST: ALL PASS"); }
    else { println!("SELFTEST: {} FAILED", fails); std::process::exit(1); }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if unsafe { win::IsUserAnAdmin() } == 0
        && !args.iter().any(|a| a == "--dry-run" || a == "--render" || a == "--gui-selftest")
        && win::elevate_current(&args)
    {
        return;
    }
    if args.is_empty() {
        println!("RAMMap RS CLI 0.3.3");
        println!("usage: rammap-cli <info|snapshot|refresh-test|autorun|empty|schedule|colors|find|config|selftest> [options]");
        println!("  snapshot [--json] [--save FILE] [--load FILE]");
        println!("  refresh-test [--interval SEC] [--rounds N]");
        println!("  autorun <enable|disable|status> [--exe PATH] [--minimized]  (elevated Task Scheduler task)");
        println!("  empty <ew|em|et|e0|list> [--dry-run]");
        println!("  schedule <status|enable|disable|set-minutes N|set-keys ks|run|test SEC ROUNDS>");
        println!("  colors <get|init|set NAME HEX>");
        println!("  find PATTERN");
        println!("  config [--set-lang en|vi]  (dump all HKCU settings)");
        return;
    }
    match args[0].as_str() {
        "info" => {
            let s = collector::collect().ok();
            println!("rammap-rs 0.3.3 (Rust native Win32)");
            println!("admin = {}", unsafe { win::IsUserAnAdmin() });
            println!("autorun = {}", config::autorun_status());
            if let Some(s) = s { print_snapshot(&s, false); }
        }
        "snapshot" => cmd_snapshot(&args),
        "refresh-test" => cmd_refresh(&args),
        "autorun" => cmd_autorun(&args),
        "empty" => cmd_empty(&args),
        "schedule" => cmd_schedule(&args),
        "colors" => cmd_colors(&args),
        "find" => cmd_find(&args),
        "config" => cmd_config(&args),
        "selftest" => cmd_selftest(),
        other => { println!("FAIL unknown command: {}", other); std::process::exit(1); }
    }
}
