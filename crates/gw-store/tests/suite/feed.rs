use super::{org_key, Fixture};
use gw_core::ports::{Change, ChangeStream, EntityKind, Expected};
use serde_json::json;
use std::time::Duration;

async fn next(stream: &mut Box<dyn ChangeStream>) -> Change {
    tokio::time::timeout(Duration::from_secs(5), stream.next())
        .await
        .expect("no change arrived within 5s")
        .expect("the feed closed")
}

pub async fn put_and_delete_are_announced(f: &Fixture) {
    let store = &f.stores.entities;
    let mut stream = f.stores.feed.subscribe().await.unwrap();
    let key = org_key(EntityKind::ApiProxy, "weather");

    store.put(&key, json!(1), Expected::Absent).await.unwrap();
    let put = |version| Change::Put {
        key: key.clone(),
        version,
    };
    assert_eq!(next(&mut stream).await, put(1));
    store.put(&key, json!(2), Expected::Any).await.unwrap();
    assert_eq!(next(&mut stream).await, put(2));

    // Refused writes and deletes of nothing are not changes.
    store
        .put(&key, json!(3), Expected::Absent)
        .await
        .unwrap_err();
    store
        .delete(&org_key(EntityKind::ApiProxy, "missing"))
        .await
        .unwrap();
    store.delete(&key).await.unwrap();
    assert_eq!(next(&mut stream).await, Change::Delete { key: key.clone() });
}

pub async fn every_subscriber_hears_changes(f: &Fixture) {
    let mut first = f.stores.feed.subscribe().await.unwrap();
    let mut second = f.stores.feed.subscribe().await.unwrap();
    let key = org_key(EntityKind::App, "app1");
    f.stores
        .entities
        .put(&key, json!({}), Expected::Any)
        .await
        .unwrap();
    let expected = Change::Put { key, version: 1 };
    assert_eq!(next(&mut first).await, expected);
    assert_eq!(next(&mut second).await, expected);
}

/// A subscriber that leaves more than `feed_capacity` changes unread has
/// lost some. It must be told to reload, then keep receiving.
pub async fn lagging_subscriber_gets_resync(f: &Fixture) {
    let store = &f.stores.entities;
    let mut lagging = f.stores.feed.subscribe().await.unwrap();
    let key = org_key(EntityKind::Deployment, "d");
    let writes = f.feed_capacity as u64 * 2 + 3;
    for n in 0..writes {
        store.put(&key, json!(n), Expected::Any).await.unwrap();
    }
    tokio::time::sleep(f.settle).await;

    assert_eq!(next(&mut lagging).await, Change::Resync);
    let mut last = next(&mut lagging).await;
    assert_ne!(
        last,
        Change::Put {
            key: key.clone(),
            version: 1
        }
    );
    while last
        != (Change::Put {
            key: key.clone(),
            version: writes,
        })
    {
        last = next(&mut lagging).await;
        assert_ne!(last, Change::Resync, "only one resync per lag");
    }
    store.delete(&key).await.unwrap();
    assert_eq!(next(&mut lagging).await, Change::Delete { key });
}
