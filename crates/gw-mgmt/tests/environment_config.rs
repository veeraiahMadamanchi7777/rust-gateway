//! Target servers, environment groups and their attachments, flow hooks.

mod support;

use reqwest::Method;
use serde_json::json;
use support::*;

#[tokio::test]
async fn target_servers_are_created_listed_updated_and_deleted() {
    let api = Api::start().await;
    api.environment("test").await;
    let server = json!({"name": "backend-1", "host": "10.0.0.1", "port": 8080, "isEnabled": true});
    let (status, _) = api
        .call(
            Method::POST,
            "/environments/test/targetservers",
            Some(server.clone()),
        )
        .await;
    assert_eq!(status, 200);
    let (status, _) = api
        .call(
            Method::POST,
            "/environments/test/targetservers",
            Some(server),
        )
        .await;
    assert_eq!(status, 409, "a second create conflicts");

    let (_, names) = api
        .call(Method::GET, "/environments/test/targetservers", None)
        .await;
    assert_eq!(names, json!(["backend-1"]));
    let changed = json!({"host": "10.0.0.2", "port": 9090});
    let path = "/environments/test/targetservers/backend-1";
    api.call(Method::PUT, path, Some(changed)).await;
    let (_, read) = api.call(Method::GET, path, None).await;
    assert_eq!(
        (read["host"].as_str(), read["name"].as_str()),
        (Some("10.0.0.2"), Some("backend-1"))
    );
    assert_eq!(api.call(Method::DELETE, path, None).await.0, 200);
    assert_eq!(api.call(Method::GET, path, None).await.0, 404);
}

async fn default_group(api: &Api) {
    api.environment("test").await;
    let group = json!({"name": "default", "hostnames": ["api.example.com"]});
    let (status, op) = api.call(Method::POST, "/envgroups", Some(group)).await;
    assert_eq!(status, 200);
    assert_eq!(op["done"].as_bool(), Some(true));
    assert_eq!(op["response"]["name"].as_str(), Some("default"));
}

#[tokio::test]
async fn env_groups_hold_attachments() {
    let api = Api::start().await;
    default_group(&api).await;
    let attachments = "/envgroups/default/attachments";
    let attach = json!({"environment": "test"});
    let (status, op) = api.call(Method::POST, attachments, Some(attach)).await;
    assert_eq!(status, 200, "{op}");
    let (_, listed) = api.call(Method::GET, attachments, None).await;
    assert_eq!(
        listed["environmentGroupAttachments"][0]["environment"],
        "test"
    );
    let missing = json!({"environment": "nope"});
    assert_eq!(
        api.call(Method::POST, attachments, Some(missing)).await.0,
        404
    );
    let one = "/envgroups/default/attachments/test";
    assert_eq!(api.call(Method::DELETE, one, None).await.0, 200);
}

#[tokio::test]
async fn an_env_group_patch_changes_its_host_names() {
    let api = Api::start().await;
    default_group(&api).await;
    let hosts = json!({"hostnames": ["a.example.com", "b.example.com"]});
    let patch = "/envgroups/default?updateMask=hostnames";
    assert_eq!(api.call(Method::PATCH, patch, Some(hosts)).await.0, 200);
    let (_, groups) = api.call(Method::GET, "/envgroups", None).await;
    assert_eq!(
        groups["environmentGroups"][0]["hostnames"][1],
        "b.example.com"
    );
}

#[tokio::test]
async fn a_flow_hook_attaches_an_existing_shared_flow() {
    let api = Api::start().await;
    api.environment("test").await;
    let hook = "/environments/test/flowhooks/PreProxyFlowHook";
    let body = json!({"sharedFlow": "security", "continueOnError": true});
    assert_eq!(
        api.call(Method::PUT, hook, Some(body.clone())).await.0,
        400,
        "no such shared flow"
    );

    api.import(
        "sharedflows",
        "security",
        example_zip("security-sharedflow"),
    )
    .await;
    assert_eq!(api.call(Method::PUT, hook, Some(body)).await.0, 200);
    let (_, read) = api.call(Method::GET, hook, None).await;
    assert_eq!(read["sharedFlow"], "security");
    let (_, points) = api
        .call(Method::GET, "/environments/test/flowhooks", None)
        .await;
    assert_eq!(points.as_array().unwrap().len(), 4);
    assert_eq!(api.call(Method::DELETE, hook, None).await.0, 200);
    assert_eq!(
        api.call(Method::GET, "/environments/test/flowhooks/Nope", None)
            .await
            .0,
        404
    );
}
