use std::time::SystemTime;

/// The current time. Code asks this instead of the system so that tests
/// for quota windows, token expiry and cache TTLs can control time.
pub trait Clock: Send + Sync {
    fn now(&self) -> SystemTime;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}
