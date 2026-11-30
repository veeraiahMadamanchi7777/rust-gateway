use gw_core::ports::{WindowAdd, WindowTotal};
use std::collections::{HashMap, VecDeque};
use std::time::SystemTime;

/// The requests of one key that may still be inside a window: when each
/// arrived and what it weighed. Requests of the same instant share an entry.
#[derive(Default)]
struct Log {
    entries: VecDeque<(SystemTime, u64)>,
    total: u64,
    /// When the newest entry leaves the window; the log is dead after it.
    ends: Option<SystemTime>,
}

impl Log {
    fn prune(&mut self, add: &WindowAdd) {
        while let Some((at, weight)) = self.entries.front().copied() {
            if at + add.length > add.now {
                break;
            }
            self.entries.pop_front();
            self.total -= weight;
        }
    }

    fn add(&mut self, add: &WindowAdd) -> WindowTotal {
        self.prune(add);
        let wanted = self.total.saturating_add(add.weight);
        if add.weight == 0 || add.limit.is_some_and(|limit| wanted > limit) {
            return WindowTotal {
                total: self.total,
                recorded: false,
            };
        }
        match self.entries.back_mut() {
            Some((at, weight)) if *at == add.now => *weight += add.weight,
            _ => self.entries.push_back((add.now, add.weight)),
        }
        self.total = wanted;
        self.ends = Some(add.now + add.length);
        WindowTotal {
            total: wanted,
            recorded: true,
        }
    }

    fn take(&mut self, mut amount: u64) {
        while let Some((_, weight)) = self.entries.front_mut() {
            let taken = amount.min(*weight);
            *weight -= taken;
            self.total -= taken;
            amount -= taken;
            if *weight > 0 {
                break;
            }
            self.entries.pop_front();
        }
    }
}

/// Exact sliding-window logs by key. Dead logs are swept as the map grows.
pub(crate) struct WindowLogs {
    logs: HashMap<String, Log>,
    sweep_at: usize,
}

const FIRST_SWEEP: usize = 1024;

impl Default for WindowLogs {
    fn default() -> Self {
        WindowLogs {
            logs: HashMap::new(),
            sweep_at: FIRST_SWEEP,
        }
    }
}

impl WindowLogs {
    pub fn add(&mut self, key: &str, add: &WindowAdd) -> WindowTotal {
        if let Some(log) = self.logs.get_mut(key) {
            return log.add(add);
        }
        if self.logs.len() >= self.sweep_at {
            let live = |log: &Log| log.ends.is_some_and(|ends| ends > add.now);
            self.logs.retain(|_, log| live(log));
            self.sweep_at = (self.logs.len() * 2).max(FIRST_SWEEP);
        }
        let mut log = Log::default();
        let total = log.add(add);
        if total.recorded {
            self.logs.insert(key.to_string(), log);
        }
        total
    }

    pub fn take(&mut self, key: &str, amount: Option<u64>) {
        match (self.logs.get_mut(key), amount) {
            (Some(log), Some(amount)) => log.take(amount),
            _ => {
                self.logs.remove(key);
            }
        }
    }
}
