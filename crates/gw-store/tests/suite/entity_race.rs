use super::{org_key, Fixture};
use gw_core::ports::{EntityKind, Expected, StoreError};
use serde_json::json;

const WRITERS: u64 = 16;

/// Runs `WRITERS` puts at once and returns how many succeeded; the rest
/// must have failed with a conflict.
async fn race(f: &Fixture, name: &str, expected: Expected) -> u64 {
    let key = org_key(EntityKind::Credential, name);
    let mut tasks = Vec::new();
    for writer in 0..WRITERS {
        let (store, key) = (f.stores.entities.clone(), key.clone());
        tasks.push(tokio::spawn(async move {
            store.put(&key, json!(writer), expected).await
        }));
    }
    let mut won = 0;
    for task in tasks {
        match task.await.unwrap() {
            Ok(_) => won += 1,
            Err(StoreError::Conflict { .. }) => {}
            Err(other) => panic!("unexpected error: {other}"),
        }
    }
    won
}

pub async fn one_concurrent_create_wins(f: &Fixture) {
    assert_eq!(race(f, "created", Expected::Absent).await, 1);
    let key = org_key(EntityKind::Credential, "created");
    assert_eq!(
        f.stores.entities.get(&key).await.unwrap().unwrap().version,
        1
    );
}

pub async fn one_concurrent_update_wins(f: &Fixture) {
    let key = org_key(EntityKind::Credential, "updated");
    f.stores
        .entities
        .put(&key, json!("start"), Expected::Absent)
        .await
        .unwrap();
    assert_eq!(race(f, "updated", Expected::Version(1)).await, 1);
    assert_eq!(
        f.stores.entities.get(&key).await.unwrap().unwrap().version,
        2
    );

    // Unconditional writes all land, each with its own version.
    assert_eq!(race(f, "updated", Expected::Any).await, WRITERS);
    let record = f.stores.entities.get(&key).await.unwrap().unwrap();
    assert_eq!(record.version, 2 + WRITERS);
}
