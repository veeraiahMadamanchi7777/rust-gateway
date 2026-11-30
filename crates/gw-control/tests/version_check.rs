//! The periodic version check reports the changes the feed never sent.

use gw_control::VersionCheck;
use gw_core::ports::{Change, ChangeStream, EntityKey, EntityKind, EntityStore, Expected, Scope};
use gw_store::memory::{LocalFeed, MemoryEntityStore};
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

const EVERY: Duration = Duration::from_millis(30);

fn server(name: &str) -> EntityKey {
    let scope = Scope::Environment("test".into());
    EntityKey::new("acme", scope, EntityKind::TargetServer, name)
}

/// A store whose changes reach `heard` only when the test sends them.
async fn fixture() -> (Arc<MemoryEntityStore>, LocalFeed, VersionCheck) {
    let lost = LocalFeed::default();
    let store = Arc::new(MemoryEntityStore::new(lost));
    let env = EntityKey::new("acme", Scope::Organization, EntityKind::Environment, "test");
    store
        .put(&env, json!({"name": "test"}), Expected::Any)
        .await
        .unwrap();
    store
        .put(&server("a"), json!({}), Expected::Any)
        .await
        .unwrap();
    let heard = LocalFeed::default();
    let check = VersionCheck::new(heard.stream(), store.clone(), "acme", EVERY);
    (store, heard, check)
}

async fn next(check: &mut VersionCheck) -> Option<Change> {
    let waited = tokio::time::timeout(Duration::from_millis(300), check.next()).await;
    waited.ok().flatten()
}

#[tokio::test]
async fn nothing_is_reported_while_the_store_is_as_it_was() {
    let (_store, _heard, mut check) = fixture().await;
    assert_eq!(next(&mut check).await, None);
}

#[tokio::test]
async fn a_write_the_feed_lost_is_reported() {
    let (store, _heard, mut check) = fixture().await;
    assert_eq!(next(&mut check).await, None);
    store
        .put(&server("a"), json!({"port": 1}), Expected::Any)
        .await
        .unwrap();
    store
        .put(&server("b"), json!({}), Expected::Any)
        .await
        .unwrap();
    let mut found = vec![
        next(&mut check).await.unwrap(),
        next(&mut check).await.unwrap(),
    ];
    found.sort_by_key(|c| format!("{c:?}"));
    let put = |name: &str, version| Change::Put {
        key: server(name),
        version,
    };
    assert_eq!(found, [put("a", 2), put("b", 1)]);
    assert_eq!(next(&mut check).await, None, "reported once");
}

#[tokio::test]
async fn a_delete_the_feed_lost_is_reported() {
    let (store, _heard, mut check) = fixture().await;
    assert_eq!(next(&mut check).await, None);
    store.delete(&server("a")).await.unwrap();
    assert_eq!(
        next(&mut check).await,
        Some(Change::Delete { key: server("a") })
    );
}

#[tokio::test]
async fn a_change_the_feed_announced_is_not_reported_again() {
    let (store, heard, mut check) = fixture().await;
    assert_eq!(next(&mut check).await, None);
    let version = store
        .put(&server("a"), json!({"port": 1}), Expected::Any)
        .await
        .unwrap();
    let announced = Change::Put {
        key: server("a"),
        version,
    };
    heard.publish(announced.clone());
    assert_eq!(next(&mut check).await, Some(announced));
    assert_eq!(next(&mut check).await, None);
}

#[tokio::test]
async fn consumer_records_are_not_checked() {
    let (store, _heard, mut check) = fixture().await;
    assert_eq!(next(&mut check).await, None);
    let app = EntityKey::new("acme", Scope::Organization, EntityKind::App, "app-1");
    store.put(&app, json!({}), Expected::Any).await.unwrap();
    assert_eq!(next(&mut check).await, None);
}
