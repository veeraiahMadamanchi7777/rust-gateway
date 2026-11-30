use super::expiring::ExpiringMap;
use async_trait::async_trait;
use gw_core::ports::{Clock, CounterStore, StoreResult};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// Counters local to this instance. A counter expires `window` after its
/// first increment, measured with the `Clock` port.
pub struct MemoryCounterStore {
    counters: Mutex<ExpiringMap<u64>>,
    clock: Arc<dyn Clock>,
}

impl MemoryCounterStore {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        MemoryCounterStore {
            counters: Mutex::default(),
            clock,
        }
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

    async fn get(&self, key: &str) -> StoreResult<u64> {
        let now = self.clock.now();
        Ok(self.lock().get(key, now).copied().unwrap_or(0))
    }

    async fn reset(&self, key: &str) -> StoreResult<()> {
        self.lock().remove(key);
        Ok(())
    }
}
