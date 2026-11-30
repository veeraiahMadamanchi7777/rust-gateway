//! Choosing adapters from configuration.

use gw_core::ports::{EntityKey, EntityKind, Expected, Scope, StoreError};
use gw_store::{HotBackend, RecordsBackend, StoreConfig};
use gw_testkit::FakeClock;
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;

fn clock() -> Arc<FakeClock> {
    Arc::new(FakeClock::default())
}

#[test]
fn defaults_to_memory() {
    let config: StoreConfig = serde_json::from_value(json!({})).unwrap();
    assert_eq!(config, StoreConfig::memory());
    assert_eq!(config.records, RecordsBackend::Memory);
    assert_eq!(config.hot, HotBackend::Memory);
}

#[test]
fn reads_every_field() {
    let config: StoreConfig = serde_json::from_value(json!({
        "records": "file",
        "hot": "redis",
        "data_dir": "/var/lib/gw",
        "redis_url": "redis://cache:6379",
        "redis_key_prefix": "edge",
        "feed_capacity": 16,
    }))
    .unwrap();
    let expected = StoreConfig::file("/var/lib/gw")
        .with_hot(HotBackend::Redis)
        .with_redis_url("redis://cache:6379")
        .with_key_prefix("edge")
        .with_feed_capacity(16);
    assert_eq!(config, expected);
    assert_eq!(config.data_dir, PathBuf::from("/var/lib/gw"));
}

#[test]
fn refuses_unknown_fields_and_backends() {
    assert!(serde_json::from_value::<StoreConfig>(json!({"record": "file"})).is_err());
    assert!(serde_json::from_value::<StoreConfig>(json!({"records": "postgres"})).is_err());
    assert!(serde_json::from_value::<StoreConfig>(json!({"hot": "file"})).is_err());
}

#[tokio::test]
async fn file_config_writes_under_the_data_directory() {
    let dir = tempfile::tempdir().unwrap();
    let stores = StoreConfig::file(dir.path()).build(clock()).await.unwrap();
    let key = EntityKey::new("acme", Scope::Organization, EntityKind::Developer, "dev");
    stores
        .entities
        .put(&key, json!({}), Expected::Absent)
        .await
        .unwrap();
    assert!(dir
        .path()
        .join("entities/acme/org/Developer/dev.json")
        .is_file());
}

#[tokio::test]
async fn a_feed_must_hold_at_least_one_change() {
    let result = StoreConfig::memory()
        .with_feed_capacity(0)
        .build(clock())
        .await;
    assert!(matches!(result, Err(StoreError::Invalid(_))));
}

#[cfg(not(feature = "redis"))]
#[tokio::test]
async fn redis_without_the_feature_is_a_clear_error() {
    let result = StoreConfig::redis("redis://127.0.0.1:1")
        .build(clock())
        .await;
    let Err(StoreError::Invalid(message)) = result else {
        panic!("expected an invalid-configuration error");
    };
    assert!(message.contains("`redis` feature"), "{message}");
}

#[cfg(feature = "redis")]
#[tokio::test]
async fn redis_needs_a_url_and_a_reachable_server() {
    let no_url = StoreConfig::memory().with_hot(HotBackend::Redis);
    assert!(matches!(
        no_url.build(clock()).await,
        Err(StoreError::Invalid(_))
    ));
    // Port 1 is never a Redis server.
    let unreachable = StoreConfig::redis("redis://127.0.0.1:1")
        .build(clock())
        .await;
    assert!(matches!(unreachable, Err(StoreError::Unavailable(_))));
}
