//! The store-backed snapshot loader builds a deployment spec from the
//! control-plane records and the bundle zips in the blob store.

mod support;

use gw_control::records::BundleType;
use gw_runtime::SnapshotLoader;
use support::*;

#[tokio::test]
async fn an_empty_store_gives_an_empty_spec() {
    let control = Control::new();
    let spec = control.loader().load_all().await.unwrap();
    assert_eq!(spec.organization, ORG);
    assert!(spec.environments.is_empty() && spec.env_groups.is_empty());
}

#[tokio::test]
async fn a_deployed_revision_is_loaded_from_its_zip() {
    let control = Control::new();
    control.environment("test").await;
    control.environment("prod").await;
    control
        .import(BundleType::Proxy, "weatherapi", "1", "weatherapi")
        .await;
    control
        .import(BundleType::Proxy, "weatherapi", "2", "weatherapi")
        .await;
    control
        .deploy("test", BundleType::Proxy, "weatherapi", "2")
        .await;

    let spec = control.loader().load_all().await.unwrap();

    let names: Vec<_> = spec.environments.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["prod", "test"]);
    let test = spec.environments.iter().find(|e| e.name == "test").unwrap();
    assert_eq!(test.proxies.len(), 1);
    assert_eq!(test.proxies[0].name, "weatherapi");
    assert_eq!(test.proxies[0].revision, "2", "the record's revision wins");
}

#[tokio::test]
async fn env_groups_carry_their_host_names_and_attached_environments() {
    let control = Control::new();
    control.environment("test").await;
    control
        .group("default", &["api.example.com"], &["test"])
        .await;
    control
        .group("partners", &["partners.example.com"], &["missing"])
        .await;

    let spec = control.loader().load_all().await.unwrap();

    let default = spec
        .env_groups
        .iter()
        .find(|g| g.name == "default")
        .unwrap();
    assert_eq!(default.hostnames, ["api.example.com"]);
    assert_eq!(default.environments, ["test"]);
    let partners = spec
        .env_groups
        .iter()
        .find(|g| g.name == "partners")
        .unwrap();
    assert!(
        partners.environments.is_empty(),
        "unknown environments are left out"
    );
}

#[tokio::test]
async fn shared_flows_and_flow_hooks_are_loaded() {
    let control = Control::new();
    control.environment("test").await;
    let dir = "security-sharedflow";
    control
        .import(BundleType::SharedFlow, "security", "1", dir)
        .await;
    control
        .deploy("test", BundleType::SharedFlow, "security", "1")
        .await;
    control.hook("test", "PreProxyFlowHook", "security").await;
    control.hook("test", "PostTargetFlowHook", "security").await;

    let spec = control.loader().load_all().await.unwrap();

    let test = &spec.environments[0];
    assert_eq!(test.shared_flows[0].name, "security");
    assert_eq!(test.flow_hooks.pre_proxy.as_deref(), Some("security"));
    assert_eq!(test.flow_hooks.post_target.as_deref(), Some("security"));
    assert_eq!(test.flow_hooks.pre_target, None);
}

#[tokio::test]
async fn a_deployment_whose_revision_is_missing_is_an_error() {
    let control = Control::new();
    control.environment("test").await;
    control
        .deploy("test", BundleType::Proxy, "ghost", "1")
        .await;

    let error = control.loader().load_all().await.unwrap_err();
    assert!(error.0.contains("ghost"), "{error}");
}
