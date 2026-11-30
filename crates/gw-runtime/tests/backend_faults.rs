//! Faults that come from the backend call: error statuses, `success.codes`
//! and an unreachable server.

mod support;

use support::*;

#[tokio::test]
async fn a_backend_error_status_enters_the_target_error_flow() {
    let backend = Backend::start("b").await;
    let mut endpoint = target("default", &backend.url());
    endpoint.fault_rules = vec![fault_rule(
        "r",
        Some("fault.name = \"ErrorResponseCode\""),
        &["top"],
    )];
    let proxy = proxy("f", "/f").marks(&["top", "after"]).target(endpoint);
    let proxy = proxy.endpoint(|e| e.post_flow.response = steps(&["after"]));
    let gw = start(spec(vec![proxy.build()])).await;

    let reply = gw.get("/f/status/503").await;

    assert_eq!(reply.status, 503);
    assert_eq!(reply.body, "b");
    assert_eq!(reply.header("x-marks"), "top");
}

#[tokio::test]
async fn success_codes_decides_which_backend_statuses_are_errors() {
    let backend = Backend::start("b").await;
    let property = with_attr(node("Property", "2xx,404"), "name", "success.codes");
    let mut endpoint = target("default", &backend.url());
    endpoint.connection = connection(vec![
        node("URL", &backend.url()),
        parent("Properties", vec![property]),
    ]);
    let proxy = proxy("f", "/f").marks(&["after"]).target(endpoint);
    let proxy = proxy.endpoint(|e| e.post_flow.response = steps(&["after"]));
    let gw = start(spec(vec![proxy.build()])).await;

    let reply = gw.get("/f/status/404").await;

    assert_eq!(reply.status, 404);
    assert_eq!(reply.header("x-marks"), "after");
}

#[tokio::test]
async fn an_unreachable_backend_is_a_503_fault() {
    let url = format!("http://127.0.0.1:{}", dead_port().await);
    let proxy = proxy("f", "/f").target(target("default", &url)).build();
    let gw = start(spec(vec![proxy])).await;

    let reply = gw.get("/f").await;

    assert_eq!(reply.status, 503);
    assert!(reply
        .body
        .contains("messaging.adaptors.http.flow.ServiceUnavailable"));
    assert!(reply
        .body
        .contains("The Service is temporarily unavailable"));
}
