use super::expiring::ExpiringMap;
use async_trait::async_trait;
use gw_core::ports::{CacheStore, Clock, StoreResult};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// A cache local to this instance. Entry lifetimes are measured with the
/// `Clock` port.
pub struct MemoryCacheStore {
    entries: Mutex<ExpiringMap<Vec<u8>>>,
    clock: Arc<dyn Clock>,
}

impl MemoryCacheStore {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        MemoryCacheStore {
            entries: Mutex::default(),
            clock,
        }
    }

    fn lock(&self) -> MutexGuard<'_, ExpiringMap<Vec<u8>>> {
        self.entries.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[async_trait]
impl CacheStore for MemoryCacheStore {
    async fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>> {
        let now = self.clock.now();
        Ok(self.lock().get(key, now).cloned())
    }

    async fn put(&self, key: &str, value: Vec<u8>, ttl: Duration) -> StoreResult<()> {
        let now = self.clock.now();
        self.lock().insert(key, value, now + ttl, now);
        Ok(())
    }

    async fn remove(&self, key: &str) -> StoreResult<()> {
        self.lock().remove(key);
        Ok(())
    }

    async fn remove_prefix(&self, prefix: &str) -> StoreResult<()> {
        self.lock().remove_prefix(prefix);
        Ok(())
    }
}
