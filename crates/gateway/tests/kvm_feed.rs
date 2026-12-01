//! A key value map changed elsewhere is dropped from this instance's
//! read cache when the change feed reports it.

use gw_core::ports::{EntityKey, EntityKind, Expected, Scope, SystemClock};
use std::sync::Arc;
use std::time::Duration;

#[tokio::test]
async fn a_map_changed_elsewhere_is_dropped_from_the_cache() {
    let stores = gw_store::StoreConfig::memory();
    let stores = stores.build(Arc::new(SystemClock)).await.unwrap();
    let changes = stores.feed.subscribe().await.unwrap();
    let task = gateway::kvm_feed::follow(changes, stores.cache.clone());
    let scope = Scope::Environment("test".into());
    let map = EntityKey::new("acme", scope, EntityKind::KeyValueMap, "settings");
    let cached = gw_domain::kvm_cache::entry_key(&map, "greeting");
    let hour = Duration::from_secs(3600);
    stores
        .cache
        .put(&cached, b"[\"hello\"]".to_vec(), hour)
        .await
        .unwrap();

    let body = serde_json::json!({"name": "settings", "entry": []});
    stores
        .entities
        .put(&map, body, Expected::Any)
        .await
        .unwrap();

    for _ in 0..200 {
        if stores.cache.get(&cached).await.unwrap().is_none() {
            task.abort();
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("the cached entry was not dropped");
}
