use std::time::{Duration, Instant};

pub fn clamp_interval(sec: u64) -> u64 { sec.clamp(1, 300) }

/// Scheduled empty runs in minutes: 1 minute .. 24 hours. Stored in seconds.
pub fn clamp_empty_interval(sec: u64) -> u64 { sec.clamp(60, 86_400) }

#[derive(Debug)]
pub struct Scheduler {
    pub interval: u64,
    pub paused: bool,
    last: Option<Instant>,
    ticks: u64,
}

impl Scheduler {
    pub fn new(interval_sec: u64) -> Self {
        Self { interval: clamp_interval(interval_sec), paused: false, last: None, ticks: 0 }
    }
    pub fn set_interval(&mut self, sec: u64) { self.interval = clamp_interval(sec); }
    /// Scheduler with a custom allowed range, used by the 30-minute empty timer.
    pub fn new_window(interval_sec: u64, min: u64, max: u64) -> Self {
        Self { interval: interval_sec.clamp(min, max), paused: false, last: None, ticks: 0 }
    }
    pub fn set_window(&mut self, sec: u64, min: u64, max: u64) { self.interval = sec.clamp(min, max); }
    pub fn ticks(&self) -> u64 { self.ticks }
    pub fn due(&self, now: Instant) -> bool {
        if self.paused { return false; }
        match self.last {
            None => true,
            Some(t) => now.duration_since(t) >= Duration::from_secs(self.interval),
        }
    }
    pub fn mark(&mut self, now: Instant) -> u64 {
        self.last = Some(now);
        self.ticks += 1;
        self.ticks
    }
    pub fn reset(&mut self) { self.last = None; self.ticks = 0; }
}

/// Runs real refresh rounds with real sleeps; CLI uses this as observable evidence.
/// Waits until `rounds` ticks actually fired (not a fixed loop count).
pub fn run_rounds(interval_sec: u64, rounds: u32, mut on_tick: impl FnMut(u32, u64, Instant)) {
    let mut s = Scheduler::new(interval_sec);
    let mut done = 0u32;
    let started = Instant::now();
    let timeout = Duration::from_secs(interval_sec.saturating_mul(rounds as u64 + 2).saturating_add(10));
    while done < rounds && started.elapsed() < timeout {
        let now = Instant::now();
        if s.due(now) {
            done += 1;
            let n = s.mark(now);
            on_tick(done, n, now);
        } else {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}
