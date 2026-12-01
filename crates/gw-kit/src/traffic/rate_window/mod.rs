//! Counting requests in a time window on top of the `CounterStore` port.
//! SpikeArrest, Quota and ResetQuota all count through this.
//!
//! Counters used per key: `key` (calendar and flexi count), `key|end`
//! (when that window ends, epoch milliseconds), `key|len` and `key|<n>`
//! (the approximate rolling window's length and buckets, used only when
//! the store keeps no window log; with one, a rolling window is exact:
//! `CounterStore::window_add`). Read-then-write
//! sequences here are not atomic across gateway instances; a count may be
//! off by the requests that raced, which Apigee's distributed quota also
//! allows.

mod approximate;
mod restore;
mod rolling;

use gw_core::ports::{CounterStore, StoreResult};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How a window is placed in time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowKind {
    /// Windows repeat back to back from a fixed start time.
    Calendar { start: SystemTime },
    /// The window is the last `length` of time before each request.
    Rolling,
    /// The window opens at the first request and lasts `length`.
    Flexi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateWindow {
    pub kind: WindowKind,
    pub length: Duration,
}

/// The state of a window after a request was counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowCount {
    /// Total weight counted in the window, including this request.
    pub used: u64,
    pub expires_at: SystemTime,
}

impl RateWindow {
    pub fn new(kind: WindowKind, length: Duration) -> Self {
        RateWindow { kind, length }
    }

    /// Count `weight` against `key` at time `now`.
    pub async fn add(
        &self,
        counters: &dyn CounterStore,
        key: &str,
        now: SystemTime,
        weight: u64,
    ) -> StoreResult<WindowCount> {
        self.add_within(counters, key, now, weight, None).await
    }

    /// As [`add`](Self::add), but a request that would take the total
    /// past `limit` is not counted; `used` then still includes it, so
    /// `used > limit` holds. (A rolling window on a store without a
    /// window log counts it all the same.)
    pub async fn add_within(
        &self,
        counters: &dyn CounterStore,
        key: &str,
        now: SystemTime,
        weight: u64,
        limit: Option<u64>,
    ) -> StoreResult<WindowCount> {
        if self.kind == WindowKind::Rolling {
            let entry = rolling::entry(now, weight, self.length, limit);
            return rolling::add(counters, key, &entry).await;
        }
        let end = self.window_end(now);
        let ttl = end.duration_since(now).unwrap_or(self.length);
        let used = match limit {
            Some(limit) => counters.increment_within(key, weight, ttl, limit).await?,
            None => counters.increment(key, weight, ttl).await?,
        };
        let end_key = end_key(key);
        if used == weight && limit.is_none_or(|limit| used <= limit) {
            set(counters, &end_key, millis(end), ttl).await?;
            return Ok(WindowCount {
                used,
                expires_at: end,
            });
        }
        let expires_at = match counters.get(&end_key).await? {
            0 => end,
            stored => from_millis(stored),
        };
        Ok(WindowCount { used, expires_at })
    }

    /// The state of the window without counting anything.
    pub async fn peek(
        &self,
        counters: &dyn CounterStore,
        key: &str,
        now: SystemTime,
    ) -> StoreResult<WindowCount> {
        if self.kind == WindowKind::Rolling {
            let entry = rolling::entry(now, 0, self.length, None);
            return rolling::add(counters, key, &entry).await;
        }
        let used = counters.get(key).await?;
        let expires_at = match counters.get(&end_key(key)).await? {
            stored if used > 0 && stored > 0 => from_millis(stored),
            _ => self.window_end(now),
        };
        Ok(WindowCount { used, expires_at })
    }

    /// Give back `amount` of what was counted for `key`, or all of it when
    /// `amount` is `None`. Works for a key counted by any kind of window.
    pub async fn restore(
        counters: &dyn CounterStore,
        key: &str,
        now: SystemTime,
        amount: Option<u64>,
    ) -> StoreResult<()> {
        restore::restore(counters, key, now, amount).await
    }

    fn window_end(&self, now: SystemTime) -> SystemTime {
        let WindowKind::Calendar { start } = self.kind else {
            return now + self.length;
        };
        let length = (self.length.as_millis() as u64).max(1);
        match millis(now).checked_sub(millis(start)) {
            Some(since_start) => now + Duration::from_millis(length - since_start % length),
            None => start,
        }
    }
}

pub(crate) fn millis(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub(crate) fn from_millis(ms: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(ms)
}

pub(crate) fn end_key(key: &str) -> String {
    format!("{key}|end")
}

/// Replace a counter's value; zero or an elapsed lifetime removes it.
pub(crate) async fn set(
    counters: &dyn CounterStore,
    key: &str,
    value: u64,
    ttl: Duration,
) -> StoreResult<()> {
    counters.reset(key).await?;
    if value > 0 && !ttl.is_zero() {
        counters.increment(key, value, ttl).await?;
    }
    Ok(())
}
