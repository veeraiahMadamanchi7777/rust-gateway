//! The metric wrappers around the storage ports pass every call through,
//! including the ones a trait answers by default.

use async_trait::async_trait;
use gw_core::ports::{EntityKey, EntityKind, EntityStore, Expected, Record, Scope, StoreResult};
use gw_runtime::observe::metrics::stores;
use gw_runtime::observe::Metrics;
use std::sync::Arc;
use std::time::Duration;

/// A store with a read cache: `get_within` answers from its copy.
struct CachingStore;

fn record(key: &EntityKey, version: u64) -> Record {
    let (key, body) = (key.clone(), serde_json::Value::Null);
    Record { key, version, body }
}

#[async_trait]
impl EntityStore for CachingStore {
    async fn get(&self, key: &EntityKey) -> StoreResult<Option<Record>> {
        Ok(Some(record(key, 2)))
    }

    async fn get_within(&self, key: &EntityKey, _: Duration) -> StoreResult<Option<Record>> {
        Ok(Some(record(key, 1)))
    }

    async fn list(&self, _: &str, _: &Scope, _: EntityKind) -> StoreResult<Vec<Record>> {
        Ok(Vec::new())
    }

    async fn put(&self, _: &EntityKey, _: serde_json::Value, _: Expected) -> StoreResult<u64> {
        Ok(1)
    }

    async fn delete(&self, _: &EntityKey) -> StoreResult<bool> {
        Ok(false)
    }
}

#[tokio::test]
async fn the_counted_entity_store_forwards_get_within() {
    let metrics = Arc::new(Metrics::default());
    let counted = stores::entities(Arc::new(CachingStore), &metrics);
    let key = EntityKey::new("acme", Scope::Organization, EntityKind::App, "a");
    let found = counted.get_within(&key, Duration::from_secs(60)).await;
    assert_eq!(found.unwrap().unwrap().version, 1, "the inner store's copy");
}
