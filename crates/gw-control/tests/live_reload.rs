//! The loader behind a `FeedSubscriber`: deployments and flow hooks take
//! effect without a restart; consumer records need no rebuild at all.

mod support;

use gw_control::records::BundleType;
use gw_core::ports::{EntityKind, Scope};
use gw_runtime::{DeploymentHandle, FeedSubscriber};
use std::sync::Arc;
use std::time::Duration;
use support::*;

async fn routed(handle: &DeploymentHandle, path: &str) -> Option<String> {
    let matched = handle.load().route("localhost", path)?;
    Some(format!("{}:{}", matched.proxy.name, matched.proxy.revision))
}

async fn eventually(handle: &DeploymentHandle, path: &str, wanted: &str) -> bool {
    for _ in 0..100 {
        if routed(handle, path).await.as_deref() == Some(wanted) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    false
}

async fn running(control: &Control) -> Arc<DeploymentHandle> {
    let subscriber = FeedSubscriber::bootstrap(control.loader(), control.builder());
    let subscriber = subscriber.await.unwrap();
    let handle = subscriber.handle();
    let feed = control.test.stores.feed.clone();
    tokio::spawn(async move { subscriber.run(feed.as_ref()).await });
    tokio::time::sleep(Duration::from_millis(20)).await;
    handle
}

async fn weather_environment(control: &Control) {
    control.environment("test").await;
    control.group("default", &["localhost"], &["test"]).await;
    for server in [
        "weather-backend-1",
        "weather-backend-2",
        "weather-backend-dr",
    ] {
        control.target_server("test", server, 9).await;
    }
    for rev in ["1", "2"] {
        control
            .import(BundleType::Proxy, "weatherapi", rev, "weatherapi")
            .await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn deploying_and_redeploying_takes_effect_without_a_restart() {
    let control = Control::new();
    weather_environment(&control).await;
    let handle = running(&control).await;
    assert_eq!(routed(&handle, "/v1/weather/current").await, None);

    control
        .deploy("test", BundleType::Proxy, "weatherapi", "1")
        .await;
    assert!(eventually(&handle, "/v1/weather/current", "weatherapi:1").await);

    control
        .deploy("test", BundleType::Proxy, "weatherapi", "2")
        .await;
    assert!(eventually(&handle, "/v1/weather/current", "weatherapi:2").await);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_consumer_key_does_not_rebuild_the_snapshot() {
    let control = Control::new();
    weather_environment(&control).await;
    control
        .deploy("test", BundleType::Proxy, "weatherapi", "1")
        .await;
    let handle = running(&control).await;
    let before = handle.load();

    let index =
        gw_core::ports::EntityKey::new(ORG, Scope::Organization, EntityKind::Credential, "k");
    control
        .put(
            index,
            &serde_json::json!({"consumerKey": "k", "appId": "a"}),
        )
        .await;
    tokio::time::sleep(Duration::from_millis(100)).await;

    assert!(
        Arc::ptr_eq(&before, &handle.load()),
        "the same snapshot serves"
    );
}
