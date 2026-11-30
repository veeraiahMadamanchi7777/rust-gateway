//! What only a shared store can be tested for: two gateway instances on
//! the same Redis agree, and a subscriber whose connection drops is told
//! to resync. Needs the `redis` feature and `REDIS_URL`, like `redis.rs`.
#![cfg(feature = "redis")]

use gw_core::ports::{Change, ChangeStream, EntityKey, EntityKind, Expected, Scope, StoreError};
use gw_store::{StoreConfig, Stores};
use gw_testkit::FakeClock;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

async fn instance(url: &str, prefix: &str, clock: &Arc<FakeClock>) -> Stores {
    let config = StoreConfig::redis(url).with_key_prefix(prefix);
    config.build(clock.clone()).await.unwrap()
}

async fn next(stream: &mut Box<dyn ChangeStream>) -> Change {
    tokio::time::timeout(Duration::from_secs(10), stream.next())
        .await
        .expect("no change arrived within 10s")
        .expect("the feed closed")
}

async fn kill_subscriber_connections(url: &str) {
    let client = redis::Client::open(url).unwrap();
    let mut conn = client.get_multiplexed_async_connection().await.unwrap();
    let killed: u32 = redis::cmd("CLIENT")
        .arg(&["KILL", "TYPE", "pubsub"])
        .query_async(&mut conn)
        .await
        .unwrap();
    assert!(killed >= 1, "there was a subscriber connection to kill");
}

async fn instances_agree(a: &Stores, b: &Stores, on_b: &mut Box<dyn ChangeStream>) {
    let key = EntityKey::new("acme", Scope::Organization, EntityKind::Credential, "key1");
    a.entities
        .put(&key, json!({"status": "approved"}), Expected::Absent)
        .await
        .unwrap();
    assert_eq!(
        next(on_b).await,
        Change::Put {
            key: key.clone(),
            version: 1
        }
    );
    let seen = b.entities.get(&key).await.unwrap().unwrap();
    assert_eq!(seen.body, json!({"status": "approved"}));

    // A writer on B that has not seen A's update is refused.
    a.entities
        .put(&key, json!({"status": "revoked"}), Expected::Version(1))
        .await
        .unwrap();
    let stale = b.entities.put(&key, json!({}), Expected::Version(1)).await;
    assert!(matches!(stale, Err(StoreError::Conflict { .. })));
    assert_eq!(next(on_b).await, Change::Put { key, version: 2 });
}

async fn instances_share_hot_state(a: &Stores, b: &Stores) {
    a.blobs.put("bundle", vec![1, 2, 3]).await.unwrap();
    assert_eq!(b.blobs.get("bundle").await.unwrap(), Some(vec![1, 2, 3]));
    let minute = Duration::from_secs(60);
    a.counters.increment("quota", 2, minute).await.unwrap();
    assert_eq!(b.counters.increment("quota", 1, minute).await.unwrap(), 3);
    a.cache
        .put("resp", b"cached".to_vec(), minute)
        .await
        .unwrap();
    assert_eq!(b.cache.get("resp").await.unwrap(), Some(b"cached".to_vec()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_instances_agree_and_resync_after_a_dropped_connection() {
    let Ok(url) = std::env::var("REDIS_URL") else {
        eprintln!("skipped: REDIS_URL is not set");
        return;
    };
    let prefix = format!("gwtest:instances:{}", std::process::id());
    let clock = Arc::new(FakeClock::default());
    let a = instance(&url, &prefix, &clock).await;
    let b = instance(&url, &prefix, &clock).await;
    let mut on_b = b.feed.subscribe().await.unwrap();
    instances_agree(&a, &b, &mut on_b).await;
    instances_share_hot_state(&a, &b).await;

    kill_subscriber_connections(&url).await;
    assert_eq!(next(&mut on_b).await, Change::Resync);

    // The re-made subscription delivers again.
    let key = EntityKey::new("acme", Scope::Organization, EntityKind::App, "after");
    a.entities.put(&key, json!(1), Expected::Any).await.unwrap();
    assert_eq!(
        next(&mut on_b).await,
        Change::Put {
            key: key.clone(),
            version: 1
        }
    );
    a.entities.delete(&key).await.unwrap();
    assert_eq!(next(&mut on_b).await, Change::Delete { key });
}
