//! The feed subscriber rebuilds the snapshot when the stores change.

mod support;

use async_trait::async_trait;
use gw_core::ports::{Change, EntityKey, EntityKind, Scope};
use gw_runtime::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use support::fakes::ManualFeed;
use support::*;

/// A loader the test edits by hand, counting how often it is asked.
#[derive(Default)]
struct FakeLoader {
    spec: Mutex<DeploymentSpec>,
    loads: AtomicUsize,
}

#[async_trait]
impl SnapshotLoader for FakeLoader {
    async fn load_all(&self) -> Result<DeploymentSpec, LoadError> {
        self.loads.fetch_add(1, Ordering::SeqCst);
        Ok(self.spec.lock().unwrap().clone())
    }
}

fn put(kind: EntityKind, name: &str) -> Change {
    let scope = Scope::Environment("test".to_string());
    let key = EntityKey::new("acme", scope, kind, name);
    Change::Put { key, version: 2 }
}

struct Fixture {
    loader: Arc<FakeLoader>,
    feed: Arc<ManualFeed>,
    gateway: Gateway,
    errors: Arc<Mutex<Option<String>>>,
}

impl Fixture {
    async fn start(first: DeploymentSpec) -> Fixture {
        let loader = Arc::new(FakeLoader::default());
        *loader.spec.lock().unwrap() = first;
        let builder = Arc::new(harness::builder(Default::default(), None));
        let subscriber = FeedSubscriber::bootstrap(loader.clone(), builder)
            .await
            .unwrap();
        let gateway = Gateway::new(subscriber.handle());
        let errors = subscriber.last_error();
        let feed = Arc::new(ManualFeed::new());
        let listening = feed.clone();
        tokio::spawn(async move { subscriber.run(listening.as_ref()).await });
        Fixture {
            loader,
            feed,
            gateway,
            errors,
        }
    }

    async fn status(&self, path: &str) -> u16 {
        let client = ClientInfo {
            host: "localhost".to_string(),
            ..Default::default()
        };
        let request = gw_core::Message::request("GET", path);
        self.gateway.handle(request, client).await.response.status
    }

    async fn status_becomes(&self, path: &str, wanted: u16) -> bool {
        for _ in 0..100 {
            if self.status(path).await == wanted {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        false
    }
}

#[tokio::test]
async fn a_deploy_change_rebuilds_the_snapshot() {
    let fixture = Fixture::start(spec(vec![proxy("a", "/a").build()])).await;
    assert_eq!(
        (fixture.status("/a").await, fixture.status("/b").await),
        (200, 404)
    );

    *fixture.loader.spec.lock().unwrap() = spec(vec![proxy("b", "/b").build()]);
    fixture.feed.publish(put(EntityKind::Deployment, "b"));

    assert!(fixture.status_becomes("/b", 200).await);
    assert_eq!(fixture.status("/a").await, 404);
}

#[tokio::test]
async fn resync_reloads_everything() {
    let fixture = Fixture::start(spec(vec![proxy("a", "/a").build()])).await;
    *fixture.loader.spec.lock().unwrap() = spec(vec![proxy("b", "/b").build()]);

    fixture.feed.publish(Change::Resync);

    assert!(fixture.status_becomes("/b", 200).await);
    assert_eq!(fixture.loader.loads.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_change_to_an_api_consumer_does_not_rebuild() {
    let fixture = Fixture::start(spec(vec![proxy("a", "/a").build()])).await;
    *fixture.loader.spec.lock().unwrap() = spec(vec![proxy("b", "/b").build()]);

    fixture.feed.publish(put(EntityKind::Credential, "key-1"));
    fixture.feed.publish(put(EntityKind::TargetServer, "t1"));

    assert!(fixture.status_becomes("/b", 200).await);
    assert_eq!(
        fixture.loader.loads.load(Ordering::SeqCst),
        2,
        "only the target server reloads"
    );
}

#[tokio::test]
async fn a_snapshot_that_fails_to_build_leaves_the_old_one_in_service() {
    let fixture = Fixture::start(spec(vec![proxy("a", "/a").build()])).await;
    let broken = proxy("b", "/b")
        .policy(policy("Broken", "bad", vec![]))
        .build();
    *fixture.loader.spec.lock().unwrap() = spec(vec![broken]);

    fixture.feed.publish(Change::Resync);

    for _ in 0..100 {
        if fixture.errors.lock().unwrap().is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let error = fixture
        .errors
        .lock()
        .unwrap()
        .clone()
        .expect("the reload failed");
    assert!(error.contains("broken on purpose"), "{error}");
    assert_eq!(
        (fixture.status("/a").await, fixture.status("/b").await),
        (200, 404)
    );
}

#[tokio::test]
async fn environment_and_attachment_changes_rebuild() {
    for kind in [EntityKind::Environment, EntityKind::EnvGroupAttachment] {
        let fixture = Fixture::start(spec(vec![proxy("a", "/a").build()])).await;
        *fixture.loader.spec.lock().unwrap() = spec(vec![proxy("b", "/b").build()]);

        fixture.feed.publish(put(kind, "x"));

        assert!(fixture.status_becomes("/b", 200).await, "{kind:?}");
    }
}
