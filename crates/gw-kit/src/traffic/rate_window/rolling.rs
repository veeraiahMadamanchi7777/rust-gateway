//! The rolling window: exact, from the store's window log, when the
//! store keeps one; otherwise approximated with plain counters.

use super::{approximate, WindowCount};
use gw_core::ports::{CounterStore, StoreResult, WindowAdd};
use std::time::{Duration, SystemTime};

pub(super) fn entry(
    now: SystemTime,
    weight: u64,
    length: Duration,
    limit: Option<u64>,
) -> WindowAdd {
    WindowAdd {
        now,
        weight,
        length,
        limit,
    }
}

pub(super) async fn add(
    counters: &dyn CounterStore,
    key: &str,
    entry: &WindowAdd,
) -> StoreResult<WindowCount> {
    let Some(total) = counters.window_add(key, entry).await? else {
        return approximate::add(counters, key, entry.now, entry.weight, entry.length).await;
    };
    let kept_out = !total.recorded && entry.weight > 0;
    let used = match kept_out {
        true => total.total.saturating_add(entry.weight),
        false => total.total,
    };
    Ok(WindowCount {
        used,
        expires_at: entry.now + entry.length,
    })
}
