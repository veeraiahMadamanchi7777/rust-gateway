//! Rolling window as a sliding-window counter: one bucket per interval,
//! and the previous bucket weighted by how much of it the window still
//! overlaps. Needs two counters instead of a log of every request.

use super::{from_millis, millis, set, WindowCount};
use gw_core::ports::{CounterStore, StoreResult};
use std::time::{Duration, SystemTime};

pub(super) fn len_key(key: &str) -> String {
    format!("{key}|len")
}

pub(super) fn bucket(key: &str, index: u64) -> String {
    format!("{key}|{index}")
}

pub(super) async fn add(
    counters: &dyn CounterStore,
    key: &str,
    now: SystemTime,
    weight: u64,
    length: Duration,
) -> StoreResult<WindowCount> {
    let len = (length.as_millis() as u64).max(1);
    let (index, into) = (millis(now) / len, millis(now) % len);
    let ttl = length * 2;
    if counters.get(&len_key(key)).await? != len {
        set(counters, &len_key(key), len, ttl).await?;
    }
    let current = counters.increment(&bucket(key, index), weight, ttl).await?;
    let previous = match index.checked_sub(1) {
        Some(prev) => counters.get(&bucket(key, prev)).await?,
        None => 0,
    };
    Ok(WindowCount {
        used: current + previous * (len - into) / len,
        expires_at: from_millis(millis(now) + len),
    })
}

pub(super) async fn restore(
    counters: &dyn CounterStore,
    key: &str,
    now: SystemTime,
    amount: Option<u64>,
) -> StoreResult<()> {
    let len = counters.get(&len_key(key)).await?;
    if len == 0 {
        return Ok(());
    }
    let index = millis(now) / len;
    let mut left = amount;
    for i in [Some(index), index.checked_sub(1)].into_iter().flatten() {
        let name = bucket(key, i);
        let used = counters.get(&name).await?;
        let take = left.map_or(used, |l| l.min(used));
        set(counters, &name, used - take, Duration::from_millis(len * 2)).await?;
        left = left.map(|l| l - take);
    }
    Ok(())
}
