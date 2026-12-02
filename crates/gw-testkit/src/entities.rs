//! A plain in-memory `EntityStore` for tests that need no change feed:
//! records by path, each put one version higher, and helpers to seed and
//! read records directly.

use async_trait::async_trait;
use gw_core::ports::*;
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct FakeEntities(Mutex<BTreeMap<String, Record>>);

impl FakeEntities {
    /// Store a record at version 1 without going through `put`.
    pub fn seed(&self, key: EntityKey, body: serde_json::Value) {
        let record = Record {
            key: key.clone(),
            version: 1,
            body,
        };
        self.0.lock().unwrap().insert(key.path(), record);
    }

    /// The body of a stored record.
    pub fn body(&self, key: &EntityKey) -> Option<serde_json::Value> {
        let all = self.0.lock().unwrap();
        all.get(&key.path()).map(|r| r.body.clone())
    }
}

#[async_trait]
impl EntityStore for FakeEntities {
    async fn get(&self, key: &EntityKey) -> StoreResult<Option<Record>> {
        Ok(self.0.lock().unwrap().get(&key.path()).cloned())
    }

    async fn list(&self, org: &str, scope: &Scope, kind: EntityKind) -> StoreResult<Vec<Record>> {
        let all = self.0.lock().unwrap();
        let wanted = |r: &&Record| r.key.org == org && &r.key.scope == scope && r.key.kind == kind;
        Ok(all.values().filter(wanted).cloned().collect())
    }

    async fn put(&self, key: &EntityKey, body: serde_json::Value, _: Expected) -> StoreResult<u64> {
        let mut all = self.0.lock().unwrap();
        let version = all.get(&key.path()).map_or(1, |r| r.version + 1);
        let record = Record {
            key: key.clone(),
            version,
            body,
        };
        all.insert(key.path(), record);
        Ok(version)
    }

    async fn delete(&self, key: &EntityKey) -> StoreResult<bool> {
        Ok(self.0.lock().unwrap().remove(&key.path()).is_some())
    }
}
