use super::expiring::ExpiringMap;
use super::window_log::WindowLogs;
use async_trait::async_trait;
use gw_core::ports::{Clock, CounterStore, StoreResult, WindowAdd, WindowTotal};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// Counters local to this instance. A counter expires `window` after its
/// first increment, measured with the `Clock` port.
pub struct MemoryCounterStore {
    counters: Mutex<ExpiringMap<u64>>,
    windows: Mutex<WindowLogs>,
    clock: Arc<dyn Clock>,
}

impl MemoryCounterStore {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        MemoryCounterStore {
            counters: Mutex::default(),
            windows: Mutex::default(),
            clock,
        }
    }

    fn windows(&self) -> MutexGuard<'_, WindowLogs> {
        self.windows.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn lock(&self) -> MutexGuard<'_, ExpiringMap<u64>> {
        self.counters.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[async_trait]
impl CounterStore for MemoryCounterStore {
    async fn increment(&self, key: &str, by: u64, window: Duration) -> StoreResult<u64> {
        let now = self.clock.now();
        let mut counters = self.lock();
        if let Some(count) = counters.get_mut(key, now) {
            *count = count.saturating_add(by);
            return Ok(*count);
        }
        counters.insert(key, by, now + window, now);
        Ok(by)
    }

    async fn increment_within(
        &self,
        key: &str,
        by: u64,
        window: Duration,
        limit: u64,
    ) -> StoreResult<u64> {
        let now = self.clock.now();
        let mut counters = self.lock();
        let current = counters.get(key, now).copied();
        let wanted = current.unwrap_or(0).saturating_add(by);
        if wanted > limit {
            return Ok(wanted);
        }
        match counters.get_mut(key, now) {
            Some(count) => *count = wanted,
            None => counters.insert(key, by, now + window, now),
        }
        Ok(wanted)
    }

    async fn get(&self, key: &str) -> StoreResult<u64> {
        let now = self.clock.now();
        Ok(self.lock().get(key, now).copied().unwrap_or(0))
    }

    async fn reset(&self, key: &str) -> StoreResult<()> {
        self.lock().remove(key);
        Ok(())
    }

    async fn window_add(&self, key: &str, add: &WindowAdd) -> StoreResult<Option<WindowTotal>> {
        Ok(Some(self.windows().add(key, add)))
    }

    async fn window_take(&self, key: &str, amount: Option<u64>) -> StoreResult<()> {
        self.windows().take(key, amount);
        Ok(())
    }
}
