//! Import and deploy the weatherapi example as a zip, then call it.

use crate::support::*;
use gw_testkit::MockBackend;

pub async fn deployed() -> (Gw, MockBackend, String) {
    let gw = Gw::start().await;
    let backend = MockBackend::start().await;
    target_servers(&gw, &backend).await;
    let rev = deploy(&gw, weather_zip(gw.dir.path())).await;
    assert_eq!(rev, "1");
    let key = consumer(&gw, 100).await;
    (gw, backend, key)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_call_with_a_key_reaches_the_backend_and_gets_the_example_headers() {
    let (gw, backend, key) = deployed().await;
    let path = format!("/v1/weather/forecast/paris?apikey={key}&units=metric");
    assert!(
        eventually(|| async { gw.get(&path).await.status() == 200 }).await,
        "the proxy is deployed"
    );

    let response = gw.get(&path).await;
    assert_eq!(response.status(), 200);
    let headers = response.headers();
    assert_eq!(
        headers["access-control-allow-origin"], "*",
        "AM-AddCorsHeaders"
    );
    assert_eq!(headers["access-control-allow-methods"], "GET, OPTIONS");
    assert!(
        !headers["x-request-id"].is_empty(),
        "X-Request-Id from {{messageid}}"
    );

    let seen = backend.last_request().expect("the backend got the request");
    assert_eq!(
        seen.path, "/data/2.5/forecast/paris",
        "target Path plus the suffix"
    );
    assert!(
        seen.query.iter().all(|(name, _)| name != "apikey"),
        "AM-RemoveApiKey: {:?}",
        seen.query
    );
    assert!(seen
        .query
        .iter()
        .any(|(name, value)| name == "units" && value == "metric"));
}

#[tokio::test(flavor = "multi_thread")]
async fn calls_without_a_valid_key_are_refused_by_the_examples_fault_rule() {
    let (gw, backend, key) = deployed().await;
    let good = format!("/v1/weather/current?apikey={key}");
    assert!(eventually(|| async { gw.get(&good).await.status() == 200 }).await);
    let before = backend.requests().len();

    for path in [
        "/v1/weather/current",
        "/v1/weather/current?apikey=not-a-key",
    ] {
        let response = gw.get(path).await;
        assert_eq!(response.status(), 401, "{path}");
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["error"], "invalid_api_key", "AM-InvalidKey: {body}");
    }
    assert_eq!(
        backend.requests().len(),
        before,
        "the backend is not called"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_resource_gets_the_raise_fault_response() {
    let (gw, _backend, key) = deployed().await;
    let path = format!("/v1/weather/nowhere?apikey={key}");
    assert!(eventually(|| async { gw.get(&path).await.status() == 404 }).await);
    let body: serde_json::Value = gw.get(&path).await.json().await.unwrap();
    assert_eq!(body["error"], "unknown_resource");
}
