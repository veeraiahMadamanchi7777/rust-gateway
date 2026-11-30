use super::LocalFeed;
use crate::expected;
use async_trait::async_trait;
use gw_core::ports::{
    Change, EntityKey, EntityKind, EntityStore, Expected, Record, Scope, StoreResult,
};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

/// Records in a map. Every put and delete is published to the feed while
/// the map is locked, so subscribers see changes in the order they happened.
pub struct MemoryEntityStore {
    records: Mutex<HashMap<EntityKey, Record>>,
    feed: LocalFeed,
}

impl MemoryEntityStore {
    pub fn new(feed: LocalFeed) -> Self {
        MemoryEntityStore {
            records: Mutex::default(),
            feed,
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<EntityKey, Record>> {
        self.records.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[async_trait]
impl EntityStore for MemoryEntityStore {
    async fn get(&self, key: &EntityKey) -> StoreResult<Option<Record>> {
        Ok(self.lock().get(key).cloned())
    }

    async fn list(&self, org: &str, scope: &Scope, kind: EntityKind) -> StoreResult<Vec<Record>> {
        let wanted = |k: &EntityKey| k.org == org && &k.scope == scope && k.kind == kind;
        let mut found: Vec<Record> = self
            .lock()
            .values()
            .filter(|record| wanted(&record.key))
            .cloned()
            .collect();
        found.sort_by(|a, b| a.key.name.cmp(&b.key.name));
        Ok(found)
    }

    async fn put(
        &self,
        key: &EntityKey,
        body: serde_json::Value,
        expected: Expected,
    ) -> StoreResult<u64> {
        let mut records = self.lock();
        let found = records.get(key).map(|record| record.version);
        expected::check(key, expected, found)?;
        let version = found.unwrap_or(0) + 1;
        let record = Record {
            key: key.clone(),
            version,
            body,
        };
        records.insert(key.clone(), record);
        self.feed.publish(Change::Put {
            key: key.clone(),
            version,
        });
        Ok(version)
    }

    async fn delete(&self, key: &EntityKey) -> StoreResult<bool> {
        let mut records = self.lock();
        let existed = records.remove(key).is_some();
        if existed {
            self.feed.publish(Change::Delete { key: key.clone() });
        }
        Ok(existed)
    }
}
