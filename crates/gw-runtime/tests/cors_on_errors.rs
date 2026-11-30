//! The CORS headers a CORS policy decided in the request flow go on every
//! response, error responses included.

mod support;

use support::*;

const ORIGIN_VAR: &str = "cross_origin_resource_sharing.allow.origin";

#[tokio::test]
async fn an_error_response_carries_the_cors_headers_decided_earlier() {
    let backend = Backend::start("b1").await;
    let proxy = proxy("orders", "/orders")
        .policy(set_var("cors", ORIGIN_VAR, "https://app.example.com"))
        .policy(fail("boom", "Boom", 403))
        .endpoint(|e| e.pre_flow.request = steps(&["cors", "boom"]))
        .target(target("default", &backend.url()))
        .build();
    let gw = start(spec(vec![proxy])).await;

    let reply = gw.get("/orders").await;

    assert_eq!(reply.status, 403);
    assert_eq!(
        reply.header("access-control-allow-origin"),
        "https://app.example.com"
    );
}

#[tokio::test]
async fn a_request_without_a_cors_decision_gets_no_cors_headers() {
    let proxy = proxy("orders", "/orders")
        .policy(fail("boom", "Boom", 403))
        .endpoint(|e| e.pre_flow.request = steps(&["boom"]))
        .build();
    let gw = start(spec(vec![proxy])).await;

    let reply = gw.get("/orders").await;

    assert_eq!(reply.status, 403);
    assert_eq!(reply.header("access-control-allow-origin"), "");
}
