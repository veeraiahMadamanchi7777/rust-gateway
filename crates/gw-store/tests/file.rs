//! The conformance suite against the file adapters, plus what only a
//! file store can get wrong: where on disk the records land.
mod suite;

use gw_core::ports::{EntityKind, Expected};
use gw_store::StoreConfig;
use gw_testkit::FakeClock;
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use suite::{env_key, org_key, Fixture};

async fn fixture_in(dir: &Path) -> Fixture {
    let clock = Arc::new(FakeClock::default());
    let config = StoreConfig::file(dir).with_feed_capacity(8);
    Fixture {
        stores: config.build(clock.clone()).await.unwrap(),
        clock,
        feed_capacity: 8,
        settle: Duration::ZERO,
        guard: None,
    }
}

async fn fixture() -> Option<Fixture> {
    let dir = tempfile::tempdir().unwrap();
    let mut fixture = fixture_in(dir.path()).await;
    fixture.guard = Some(Box::new(dir));
    Some(fixture)
}

conformance!(fixture());

fn files_under(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files_under(&path));
        } else if path.file_name().is_some_and(|name| name != ".lock") {
            // `entities/.lock` is the cross-process write lock.
            found.push(path.to_string_lossy().into_owned());
        }
    }
    found.sort();
    found
}

#[tokio::test]
async fn a_record_is_one_json_file_at_its_key_path() {
    let dir = tempfile::tempdir().unwrap();
    let f = fixture_in(dir.path()).await;
    let key = env_key("test", EntityKind::TargetServer, "target1");
    f.stores
        .entities
        .put(&key, json!({"host": "h"}), Expected::Absent)
        .await
        .unwrap();

    let file = dir
        .path()
        .join("entities/acme/env/test/TargetServer/target1.json");
    let stored: gw_core::ports::Record =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!((stored.key, stored.version), (key, 1));
    assert_eq!(stored.body, json!({"host": "h"}));
    assert_eq!(
        files_under(dir.path()).len(),
        1,
        "no temporary file left behind"
    );
}

#[tokio::test]
async fn records_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let key = org_key(EntityKind::ApiProduct, "gold");
    {
        let f = fixture_in(dir.path()).await;
        f.stores
            .entities
            .put(&key, json!(1), Expected::Absent)
            .await
            .unwrap();
        f.stores
            .entities
            .put(&key, json!(2), Expected::Version(1))
            .await
            .unwrap();
        f.stores
            .blobs
            .put("bundle.zip", b"zip".to_vec())
            .await
            .unwrap();
    }
    let f = fixture_in(dir.path()).await;
    let record = f.stores.entities.get(&key).await.unwrap().unwrap();
    assert_eq!((record.version, record.body), (2, json!(2)));
    assert_eq!(
        f.stores
            .entities
            .put(&key, json!(3), Expected::Any)
            .await
            .unwrap(),
        3
    );
    assert_eq!(
        f.stores.blobs.get("bundle.zip").await.unwrap(),
        Some(b"zip".to_vec())
    );
}

#[tokio::test]
async fn hostile_names_stay_inside_the_data_directory() {
    let outer = tempfile::tempdir().unwrap();
    let data = outer.path().join("deep/data");
    let f = fixture_in(&data).await;
    for name in ["../../../escape", "..", "/etc/passwd", "a/../../b", "..\\x"] {
        let key = gw_core::ports::EntityKey::new(
            name,
            gw_core::ports::Scope::Environment(name.into()),
            EntityKind::App,
            name,
        );
        f.stores
            .entities
            .put(&key, json!(name), Expected::Absent)
            .await
            .unwrap();
        f.stores
            .blobs
            .put(name, name.as_bytes().to_vec())
            .await
            .unwrap();
    }
    let prefix = data.to_string_lossy().into_owned();
    let files = files_under(outer.path());
    assert_eq!(files.len(), 10);
    for file in files {
        assert!(file.starts_with(&prefix), "{file} escaped {prefix}");
        let dotted = Path::new(&file).components().any(|c| c.as_os_str() == "..");
        assert!(!dotted, "{file} has a dot segment");
    }
}

#[tokio::test]
async fn an_empty_name_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let f = fixture_in(dir.path()).await;
    let key = org_key(EntityKind::App, "");
    let result = f.stores.entities.put(&key, json!(1), Expected::Any).await;
    assert!(matches!(
        result,
        Err(gw_core::ports::StoreError::Invalid(_))
    ));
}
