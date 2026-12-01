//! The entity store with the consumer record cache in front of it.
//! `get` and `list` always read the store; `get_within` may answer from
//! the cache; `put` and `delete` drop the record from the cache once the
//! store has been written.

use super::{is_cached, EntityCache};
use async_trait::async_trait;
use gw_core::ports::{EntityKey, EntityKind, EntityStore, Expected, Record, Scope, StoreResult};
use std::sync::Arc;
use std::time::Duration;

pub struct CachedEntities {
    inner: Arc<dyn EntityStore>,
    cache: Arc<EntityCache>,
}

impl CachedEntities {
    pub fn new(inner: Arc<dyn EntityStore>, cache: Arc<EntityCache>) -> Self {
        CachedEntities { inner, cache }
    }

    /// Drop a record that was just written, even when the write failed
    /// (it may have reached the store all the same).
    fn forget(&self, key: &EntityKey) {
        if is_cached(key.kind) {
            self.cache.invalidate(key);
        }
    }
}

#[async_trait]
impl EntityStore for CachedEntities {
    async fn get(&self, key: &EntityKey) -> StoreResult<Option<Record>> {
        self.inner.get(key).await
    }

    async fn get_within(&self, key: &EntityKey, max_age: Duration) -> StoreResult<Option<Record>> {
        if !is_cached(key.kind) {
            return self.inner.get_within(key, max_age).await;
        }
        if let Some(cached) = self.cache.lookup(key, max_age) {
            return Ok(cached);
        }
        let epoch = self.cache.epoch();
        let record = self.inner.get(key).await?;
        self.cache.store(key, record.clone(), epoch);
        Ok(record)
    }

    async fn list(&self, org: &str, scope: &Scope, kind: EntityKind) -> StoreResult<Vec<Record>> {
        self.inner.list(org, scope, kind).await
    }

    async fn put(
        &self,
        key: &EntityKey,
        body: serde_json::Value,
        expected: Expected,
    ) -> StoreResult<u64> {
        let written = self.inner.put(key, body, expected).await;
        self.forget(key);
        written
    }

    async fn delete(&self, key: &EntityKey) -> StoreResult<bool> {
        let deleted = self.inner.delete(key).await;
        self.forget(key);
        deleted
    }
}
