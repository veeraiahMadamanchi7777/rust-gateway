//! `FeedSubscriber::follow`: a stream subscribed before the first
//! snapshot loads misses nothing.

mod support;

use async_trait::async_trait;
use gw_core::ports::{Change, ChangeFeed, EntityKey, EntityKind, Scope};
use gw_runtime::*;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use support::fakes::ManualFeed;
use support::*;

#[derive(Default)]
struct FakeLoader {
    spec: Mutex<DeploymentSpec>,
}

#[async_trait]
impl SnapshotLoader for FakeLoader {
    async fn load_all(&self) -> Result<DeploymentSpec, LoadError> {
        Ok(self.spec.lock().unwrap().clone())
    }
}

fn put(kind: EntityKind, name: &str) -> Change {
    let key = EntityKey::new("acme", Scope::Environment("test".into()), kind, name);
    Change::Put { key, version: 2 }
}

#[tokio::test]
async fn a_change_made_after_subscribing_but_before_following_is_not_lost() {
    let feed = ManualFeed::new();
    let changes = feed.subscribe().await.unwrap();
    let loader = Arc::new(FakeLoader::default());
    *loader.spec.lock().unwrap() = spec(vec![proxy("a", "/a").build()]);
    let builder = Arc::new(harness::builder(Default::default(), None));
    let subscriber = FeedSubscriber::bootstrap(loader.clone(), builder)
        .await
        .unwrap();
    let gateway = Gateway::new(subscriber.handle());

    *loader.spec.lock().unwrap() = spec(vec![proxy("b", "/b").build()]);
    feed.publish(put(EntityKind::Deployment, "b"));
    tokio::spawn(subscriber.follow(changes));

    let client = ClientInfo {
        host: "localhost".into(),
        ..Default::default()
    };
    for _ in 0..100 {
        let request = gw_core::Message::request("GET", "/b");
        if gateway
            .handle(request, client.clone())
            .await
            .response
            .status
            == 200
        {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the change published before following was not applied");
}
