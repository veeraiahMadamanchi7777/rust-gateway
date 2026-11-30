//! Import, list and deploy proxies and shared flows.

mod support;

use reqwest::Method;
use support::*;

#[tokio::test]
async fn a_request_without_the_admin_token_is_refused() {
    let api = Api::start().await;
    let response = reqwest::get(format!("{}/apis", api.base)).await.unwrap();
    assert_eq!(response.status().as_u16(), 401);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["error"]["status"], "UNAUTHENTICATED");
}

#[tokio::test]
async fn importing_a_zip_creates_numbered_revisions() {
    let api = Api::start().await;
    let (status, first) = api
        .import("apis", "weather", example_zip("weatherapi"))
        .await;
    assert_eq!(status, 200, "{first}");
    assert_eq!(first["revision"], "1");
    assert_eq!(first["basepaths"][0], "/v1/weather");
    let (_, second) = api
        .import("apis", "weather", example_zip("weatherapi"))
        .await;
    assert_eq!(second["revision"], "2");

    let (_, list) = api.call(Method::GET, "/apis", None).await;
    assert_eq!(list["proxies"][0]["name"], "weather");
    assert_eq!(list["proxies"][0]["latestRevisionId"], "2");
    let (_, revisions) = api.call(Method::GET, "/apis/weather/revisions", None).await;
    assert_eq!(revisions, serde_json::json!(["1", "2"]));
}

#[tokio::test]
async fn a_raw_zip_body_is_accepted_and_a_bad_bundle_is_refused() {
    let api = Api::start().await;
    let path = "/sharedflows?action=import&name=security";
    let raw = api
        .request(Method::POST, path)
        .body(example_zip("security-sharedflow"));
    let (status, body) = api.send(raw).await;
    assert_eq!((status, body["revision"].as_str()), (200, Some("1")));

    let (status, body) = api.import("apis", "broken", b"not a zip".to_vec()).await;
    assert_eq!(status, 400, "{body}");
    let (status, _) = api
        .import("apis", "wrong", example_zip("security-sharedflow"))
        .await;
    assert_eq!(status, 400, "a shared flow is not a proxy");
}

#[tokio::test]
async fn deploying_needs_the_environment_and_the_revision() {
    let api = Api::start().await;
    api.import("apis", "weather", example_zip("weatherapi"))
        .await;
    let deploy = "/environments/test/apis/weather/revisions/1/deployments";
    assert_eq!(api.call(Method::POST, deploy, None).await.0, 404);

    api.environment("test").await;
    let (status, deployment) = api.call(Method::POST, deploy, None).await;
    assert_eq!(status, 200, "{deployment}");
    assert_eq!(deployment["revision"], "1");
    let missing = "/environments/test/apis/weather/revisions/9/deployments";
    assert_eq!(api.call(Method::POST, missing, None).await.0, 404);
}

#[tokio::test]
async fn a_second_revision_needs_override_and_undeploy_removes_it() {
    let api = Api::start().await;
    api.environment("test").await;
    for _ in 0..2 {
        api.import("apis", "weather", example_zip("weatherapi"))
            .await;
    }
    let path = |rev: &str| format!("/environments/test/apis/weather/revisions/{rev}/deployments");
    api.call(Method::POST, &path("1"), None).await;
    assert_eq!(api.call(Method::POST, &path("2"), None).await.0, 400);
    let replace = format!("{}?override=true", path("2"));
    assert_eq!(api.call(Method::POST, &replace, None).await.0, 200);

    let (_, listed) = api.call(Method::GET, "/deployments", None).await;
    assert_eq!(listed["deployments"][0]["revision"], "2");
    assert_eq!(api.call(Method::DELETE, &path("1"), None).await.0, 404);
    assert_eq!(api.call(Method::DELETE, &path("2"), None).await.0, 200);
    let (_, listed) = api.call(Method::GET, "/deployments", None).await;
    assert_eq!(listed["deployments"], serde_json::json!([]));
}
