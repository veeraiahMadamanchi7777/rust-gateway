//! The consumer record cache: what is served from it, for how long, and
//! what drops a record.

use async_trait::async_trait;
use gw_core::ports::{EntityKey, EntityKind, EntityStore, Expected, Record, Scope, StoreResult};
use gw_domain::entity_cache::{CachedEntities, EntityCache};
use gw_testkit::FakeClock;
use serde_json::json;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A store that counts its reads.
#[derive(Default)]
struct Counting {
    records: Mutex<HashMap<EntityKey, Record>>,
    reads: AtomicUsize,
}

#[async_trait]
impl EntityStore for Counting {
    async fn get(&self, key: &EntityKey) -> StoreResult<Option<Record>> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        Ok(self.records.lock().unwrap().get(key).cloned())
    }
    async fn list(&self, _: &str, _: &Scope, _: EntityKind) -> StoreResult<Vec<Record>> {
        Ok(Vec::new())
    }
    async fn put(&self, key: &EntityKey, body: serde_json::Value, _: Expected) -> StoreResult<u64> {
        let record = Record {
            key: key.clone(),
            version: 1,
            body,
        };
        self.records.lock().unwrap().insert(key.clone(), record);
        Ok(1)
    }
    async fn delete(&self, key: &EntityKey) -> StoreResult<bool> {
        Ok(self.records.lock().unwrap().remove(key).is_some())
    }
}

struct Fixture {
    store: Arc<Counting>,
    clock: Arc<FakeClock>,
    cache: Arc<EntityCache>,
    cached: CachedEntities,
}

fn fixture(limit: u64) -> Fixture {
    let store = Arc::new(Counting::default());
    let clock = Arc::new(FakeClock::default());
    let cache = Arc::new(EntityCache::new(clock.clone(), Duration::from_secs(limit)));
    let cached = CachedEntities::new(store.clone(), cache.clone());
    Fixture {
        store,
        clock,
        cache,
        cached,
    }
}

fn app_key() -> EntityKey {
    EntityKey::new("acme", Scope::Organization, EntityKind::App, "app-1")
}

const MINUTE: Duration = Duration::from_secs(60);

impl Fixture {
    fn reads(&self) -> usize {
        self.store.reads.load(Ordering::SeqCst)
    }
    async fn status(&self, max_age: Duration) -> Option<String> {
        let record = self.cached.get_within(&app_key(), max_age).await.unwrap();
        record.map(|r| r.body["status"].as_str().unwrap().to_string())
    }
}

#[tokio::test]
async fn a_second_read_within_the_age_is_served_from_the_cache() {
    let f = fixture(180);
    f.cached
        .put(&app_key(), json!({"status": "approved"}), Expected::Any)
        .await
        .unwrap();
    assert_eq!(f.status(MINUTE).await.as_deref(), Some("approved"));
    assert_eq!(f.status(MINUTE).await.as_deref(), Some("approved"));
    assert_eq!(f.reads(), 1);
}

#[tokio::test]
async fn a_record_older_than_the_callers_age_is_read_again() {
    let f = fixture(180);
    f.cached
        .put(&app_key(), json!({"status": "approved"}), Expected::Any)
        .await
        .unwrap();
    f.status(MINUTE).await;
    f.clock.advance(Duration::from_secs(30));
    f.status(MINUTE).await;
    assert_eq!(f.reads(), 1);
    f.status(Duration::from_secs(30)).await;
    assert_eq!(f.reads(), 2);
}

#[tokio::test]
async fn the_cache_limit_caps_what_a_caller_may_ask_for() {
    let f = fixture(10);
    f.cached
        .put(&app_key(), json!({"status": "approved"}), Expected::Any)
        .await
        .unwrap();
    f.status(MINUTE).await;
    f.clock.advance(Duration::from_secs(10));
    f.status(MINUTE).await;
    assert_eq!(f.reads(), 2);
}

#[tokio::test]
async fn a_write_through_the_cache_is_seen_at_once() {
    let f = fixture(180);
    f.cached
        .put(&app_key(), json!({"status": "approved"}), Expected::Any)
        .await
        .unwrap();
    f.status(MINUTE).await;
    f.cached
        .put(&app_key(), json!({"status": "revoked"}), Expected::Any)
        .await
        .unwrap();
    assert_eq!(f.status(MINUTE).await.as_deref(), Some("revoked"));
    f.cached.delete(&app_key()).await.unwrap();
    assert_eq!(f.status(MINUTE).await, None);
}

#[tokio::test]
async fn a_change_behind_the_caches_back_is_seen_once_invalidated() {
    let f = fixture(180);
    f.store
        .put(&app_key(), json!({"status": "approved"}), Expected::Any)
        .await
        .unwrap();
    f.status(MINUTE).await;
    f.store
        .put(&app_key(), json!({"status": "revoked"}), Expected::Any)
        .await
        .unwrap();
    assert_eq!(f.status(MINUTE).await.as_deref(), Some("approved"));
    f.cache.invalidate(&app_key());
    assert_eq!(f.status(MINUTE).await.as_deref(), Some("revoked"));
}

#[tokio::test]
async fn a_missing_record_is_cached_until_it_is_written() {
    let f = fixture(180);
    assert_eq!(f.status(MINUTE).await, None);
    assert_eq!(f.status(MINUTE).await, None);
    assert_eq!(f.reads(), 1);
    f.cached
        .put(&app_key(), json!({"status": "approved"}), Expected::Any)
        .await
        .unwrap();
    assert_eq!(f.status(MINUTE).await.as_deref(), Some("approved"));
}

#[test]
fn a_read_that_began_before_an_invalidation_is_not_kept() {
    let f = fixture(180);
    let epoch = f.cache.epoch();
    f.cache.invalidate(&app_key());
    f.cache.store(&app_key(), None, epoch);
    assert!(f.cache.is_empty());
    f.cache.store(&app_key(), None, f.cache.epoch());
    assert_eq!(f.cache.len(), 1);
}

#[tokio::test]
async fn a_resync_empties_the_cache() {
    let f = fixture(180);
    f.status(MINUTE).await;
    f.cache.clear();
    assert!(f.cache.is_empty());
}

#[tokio::test]
async fn other_records_and_a_zero_limit_are_never_cached() {
    let f = fixture(0);
    f.status(MINUTE).await;
    f.status(MINUTE).await;
    assert_eq!(f.reads(), 2);
    let g = fixture(180);
    let token = EntityKey::new("acme", Scope::Organization, EntityKind::AccessToken, "t");
    g.cached.get_within(&token, MINUTE).await.unwrap();
    g.cached.get_within(&token, MINUTE).await.unwrap();
    assert_eq!(g.reads(), 2);
}
