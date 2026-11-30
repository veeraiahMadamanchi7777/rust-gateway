use std::time::{Duration, SystemTime};

/// One request against an exact sliding-window log (see
/// [`CounterStore::window_add`](super::CounterStore::window_add)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowAdd {
    pub now: SystemTime,
    /// What to record; zero only reads the total.
    pub weight: u64,
    /// How far back the window reaches from `now`.
    pub length: Duration,
    /// When set, nothing is recorded if the total would pass it.
    pub limit: Option<u64>,
}

/// The state of a sliding window after a [`WindowAdd`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowTotal {
    /// The weight recorded in the window, this request's included when
    /// it was recorded.
    pub total: u64,
    /// False when the limit kept this request out of the log.
    pub recorded: bool,
}
