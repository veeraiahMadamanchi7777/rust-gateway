//! Two file stores on one data directory, as two processes would have.

use gw_core::ports::{Change, EntityKey, EntityKind, Expected, Scope, StoreError};
use gw_store::{StoreConfig, Stores};
use gw_testkit::FakeClock;
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

async fn open(dir: &Path) -> Stores {
    let config = StoreConfig {
        file_poll_ms: 20,
        ..StoreConfig::file(dir)
    };
    config.build(Arc::new(FakeClock::default())).await.unwrap()
}

fn key(name: &str) -> EntityKey {
    let scope = Scope::Environment("test".into());
    EntityKey::new("acme", scope, EntityKind::TargetServer, name)
}

async fn next(stream: &mut Box<dyn gw_core::ports::ChangeStream>) -> Change {
    let waited = tokio::time::timeout(Duration::from_secs(5), stream.next()).await;
    waited
        .expect("a change is announced")
        .expect("the feed is open")
}

#[tokio::test]
async fn a_write_by_one_process_is_announced_by_the_other() {
    let dir = tempfile::tempdir().unwrap();
    let (first, second) = (open(dir.path()).await, open(dir.path()).await);
    let mut heard = first.feed.subscribe().await.unwrap();
    tokio::time::sleep(Duration::from_millis(60)).await;
    let a = key("a");

    let put = second.entities.put(&a, json!({"n": 1}), Expected::Absent);
    assert_eq!(put.await.unwrap(), 1);
    let expected = Change::Put {
        key: key("a"),
        version: 1,
    };
    assert_eq!(next(&mut heard).await, expected);

    let put = second
        .entities
        .put(&a, json!({"n": 2}), Expected::Version(1));
    assert_eq!(put.await.unwrap(), 2);
    let expected = Change::Put {
        key: key("a"),
        version: 2,
    };
    assert_eq!(next(&mut heard).await, expected);

    assert!(second.entities.delete(&key("a")).await.unwrap());
    assert_eq!(next(&mut heard).await, Change::Delete { key: key("a") });
}

#[tokio::test]
async fn a_process_does_not_announce_its_own_write_twice() {
    let dir = tempfile::tempdir().unwrap();
    let first = open(dir.path()).await;
    let mut heard = first.feed.subscribe().await.unwrap();
    first
        .entities
        .put(&key("a"), json!({}), Expected::Any)
        .await
        .unwrap();
    first
        .entities
        .put(&key("b"), json!({}), Expected::Any)
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    first
        .entities
        .put(&key("c"), json!({}), Expected::Any)
        .await
        .unwrap();
    let names: Vec<String> = [
        next(&mut heard).await,
        next(&mut heard).await,
        next(&mut heard).await,
    ]
    .into_iter()
    .map(|c| match c {
        Change::Put { key, .. } => key.name,
        other => panic!("unexpected {other:?}"),
    })
    .collect();
    assert_eq!(names, ["a", "b", "c"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn only_one_of_two_processes_creates_a_record() {
    let dir = tempfile::tempdir().unwrap();
    let (first, second) = (open(dir.path()).await, open(dir.path()).await);
    for round in 0..50 {
        let name = format!("r{round}");
        let (a, b) = (first.entities.clone(), second.entities.clone());
        let (ka, kb) = (key(&name), key(&name));
        let one = tokio::spawn(async move { a.put(&ka, json!({"by": 1}), Expected::Absent).await });
        let two = tokio::spawn(async move { b.put(&kb, json!({"by": 2}), Expected::Absent).await });
        let outcomes = [one.await.unwrap(), two.await.unwrap()];
        let won = outcomes.iter().filter(|o| o.is_ok()).count();
        let lost = outcomes.iter();
        let lost = lost
            .filter(|o| matches!(o, Err(StoreError::Conflict { .. })))
            .count();
        assert_eq!((won, lost), (1, 1), "round {round}: {outcomes:?}");
    }
}
