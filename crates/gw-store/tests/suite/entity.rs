use super::{env_key, org_key, Fixture};
use gw_core::ports::{EntityKey, EntityKind, EntityStore, Expected, Scope, StoreError};
use serde_json::{json, Value};

/// The stored version and body, or `None` when there is no record.
async fn stored(store: &dyn EntityStore, key: &EntityKey) -> Option<(u64, Value)> {
    let record = store.get(key).await.unwrap()?;
    assert_eq!(&record.key, key);
    Some((record.version, record.body))
}

pub async fn create_and_update(f: &Fixture) {
    let store = f.stores.entities.as_ref();
    let key = org_key(EntityKind::ApiProduct, "gold");
    assert_eq!(stored(store, &key).await, None);

    let created = store.put(&key, json!({"q": 1}), Expected::Any).await;
    assert_eq!(created.unwrap(), 1);
    assert_eq!(stored(store, &key).await, Some((1, json!({"q": 1}))));
    let updated = store.put(&key, json!({"q": 2}), Expected::Any).await;
    assert_eq!(updated.unwrap(), 2);
    assert_eq!(stored(store, &key).await, Some((2, json!({"q": 2}))));
}

pub async fn delete_removes_the_record(f: &Fixture) {
    let store = f.stores.entities.as_ref();
    let key = org_key(EntityKind::ApiProduct, "gold");
    assert!(!store.delete(&key).await.unwrap());
    store.put(&key, json!(1), Expected::Any).await.unwrap();
    assert!(store.delete(&key).await.unwrap());
    assert_eq!(stored(store, &key).await, None);
    assert!(!store.delete(&key).await.unwrap());
}

fn assert_conflict<T: std::fmt::Debug>(result: Result<T, StoreError>) {
    assert!(
        matches!(result, Err(StoreError::Conflict { .. })),
        "expected a conflict, got {result:?}"
    );
}

pub async fn expected_absent_creates_only(f: &Fixture) {
    let store = &f.stores.entities;
    let key = org_key(EntityKind::Developer, "a@example.com");
    assert_eq!(
        store
            .put(&key, json!("first"), Expected::Absent)
            .await
            .unwrap(),
        1
    );
    assert_conflict(store.put(&key, json!("second"), Expected::Absent).await);
    let record = store.get(&key).await.unwrap().unwrap();
    assert_eq!((record.version, record.body), (1, json!("first")));

    // Once deleted, the name can be created again.
    store.delete(&key).await.unwrap();
    assert_eq!(
        store
            .put(&key, json!("third"), Expected::Absent)
            .await
            .unwrap(),
        1
    );
}

pub async fn expected_version_updates_only(f: &Fixture) {
    let store = &f.stores.entities;
    let key = env_key("test", EntityKind::TargetServer, "t1");
    assert_conflict(store.put(&key, json!(0), Expected::Version(1)).await);
    assert_eq!(store.get(&key).await.unwrap(), None);

    store.put(&key, json!(1), Expected::Absent).await.unwrap();
    assert_eq!(
        store
            .put(&key, json!(2), Expected::Version(1))
            .await
            .unwrap(),
        2
    );
    // A writer still holding version 1 must be refused.
    assert_conflict(store.put(&key, json!(3), Expected::Version(1)).await);
    assert_conflict(store.put(&key, json!(3), Expected::Version(3)).await);
    let record = store.get(&key).await.unwrap().unwrap();
    assert_eq!((record.version, record.body), (2, json!(2)));
    assert_eq!(
        store
            .put(&key, json!(3), Expected::Version(2))
            .await
            .unwrap(),
        3
    );
}

async fn names(store: &dyn EntityStore, scope: &Scope, kind: EntityKind) -> Vec<String> {
    let listed = store.list("acme", scope, kind).await.unwrap();
    for record in &listed {
        assert_eq!(
            (record.version, &record.body),
            (1, &json!(record.key.path()))
        );
    }
    listed.into_iter().map(|record| record.key.name).collect()
}

pub async fn list_by_org_scope_kind(f: &Fixture) {
    let store = f.stores.entities.as_ref();
    let test = Scope::Environment("test".into());
    let proxy = Scope::Proxy("test".into());
    let keys = [
        env_key("test", EntityKind::TargetServer, "b"),
        env_key("test", EntityKind::TargetServer, "a"),
        env_key("prod", EntityKind::TargetServer, "p"),
        env_key("test", EntityKind::KeyValueMap, "k"),
        org_key(EntityKind::TargetServer, "o"),
        EntityKey::new("other", test.clone(), EntityKind::TargetServer, "x"),
        EntityKey::new("acme", proxy.clone(), EntityKind::TargetServer, "y"),
    ];
    for key in &keys {
        let body = json!(key.path());
        store.put(key, body, Expected::Absent).await.unwrap();
    }
    // Sorted by name, and nothing from another org, scope or kind.
    assert_eq!(
        names(store, &test, EntityKind::TargetServer).await,
        ["a", "b"]
    );
    assert_eq!(names(store, &proxy, EntityKind::TargetServer).await, ["y"]);
    assert_eq!(names(store, &test, EntityKind::KeyValueMap).await, ["k"]);
    assert!(names(store, &test, EntityKind::Developer).await.is_empty());

    store.delete(&keys[1]).await.unwrap();
    assert_eq!(names(store, &test, EntityKind::TargetServer).await, ["b"]);
}

/// Names come from API callers, so anything may arrive: path separators,
/// dot segments, characters with a meaning to the adapter's key syntax.
pub async fn unusual_names_round_trip(f: &Fixture) {
    let store = &f.stores.entities;
    let names = [
        "../../escape",
        "..",
        ".hidden",
        "a/b",
        "a%2Fb",
        "a b*?[x]:é",
        "a",
    ];
    for name in names {
        let key = org_key(EntityKind::App, name);
        store
            .put(&key, json!(name), Expected::Absent)
            .await
            .unwrap();
    }
    for name in names {
        let record = store.get(&org_key(EntityKind::App, name)).await.unwrap();
        assert_eq!(record.unwrap().body, json!(name), "name {name:?}");
    }
    let listed = store
        .list("acme", &Scope::Organization, EntityKind::App)
        .await
        .unwrap();
    assert_eq!(listed.len(), names.len());
    assert!(store
        .delete(&org_key(EntityKind::App, "a/b"))
        .await
        .unwrap());
    assert!(store
        .get(&org_key(EntityKind::App, "a%2Fb"))
        .await
        .unwrap()
        .is_some());
}
