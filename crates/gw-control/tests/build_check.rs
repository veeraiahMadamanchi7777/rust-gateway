//! A deployment is tried before it is recorded: one that would not build
//! is refused, and the snapshot in service is not touched.

mod support;

use gw_control::records::BundleType;
use gw_control::{BuildCheck, DeployCheck};
use support::*;

async fn checker(control: &Control) -> BuildCheck {
    control.environment("test").await;
    control
        .import(BundleType::Proxy, "weatherapi", "1", "weatherapi")
        .await;
    BuildCheck::new(control.loader(), control.builder())
}

#[tokio::test]
async fn a_revision_whose_target_servers_are_missing_is_refused() {
    let control = Control::new();
    let check = checker(&control).await;
    let error = check
        .check("test", BundleType::Proxy, "weatherapi", "1")
        .await;
    let error = error.unwrap_err();
    assert!(error.contains("weather-backend"), "{error}");
}

#[tokio::test]
async fn a_revision_that_builds_is_accepted() {
    let control = Control::new();
    let check = checker(&control).await;
    for server in [
        "weather-backend-1",
        "weather-backend-2",
        "weather-backend-dr",
    ] {
        control.target_server("test", server, 9).await;
    }
    check
        .check("test", BundleType::Proxy, "weatherapi", "1")
        .await
        .unwrap();
}
