//! A policy that has answered the request itself (a ResponseCache hit, a
//! CORS preflight) sets `gw_core::SKIP_TO_RESPONSE`: the rest of the request
//! flow and the backend call are skipped and the response flows run.

mod support;

use gw_core::SKIP_TO_RESPONSE;
use support::*;

fn skip() -> gw_core::PolicyDef {
    set_var("skip", SKIP_TO_RESPONSE, "true")
}

#[tokio::test]
async fn skipping_in_the_proxy_request_flow_jumps_to_the_proxy_response_flow() {
    let backend = Backend::start("b1").await;
    let proxy = proxy("orders", "/orders")
        .marks(&["a", "b", "c", "r"])
        .policy(skip())
        .endpoint(|e| {
            e.pre_flow = flow("PreFlow", None, &["a", "skip", "b"], &["r"]);
            e.post_flow = flow("PostFlow", None, &["c"], &[]);
        })
        .target(target("default", &backend.url()))
        .build();
    let gw = start(spec(vec![proxy])).await;

    let reply = gw.get("/orders").await;

    assert_eq!(reply.status, 200);
    assert_eq!(reply.header("x-marks"), "a,r");
    assert_eq!(backend.hits(), 0, "the backend is not called");
}

#[tokio::test]
async fn skipping_in_the_target_request_flow_skips_the_backend_call() {
    let backend = Backend::start("b1").await;
    let mut endpoint = target("default", &backend.url());
    endpoint.pre_flow = flow("PreFlow", None, &["t1", "skip", "t2"], &["tr"]);
    let proxy = proxy("orders", "/orders")
        .marks(&["t1", "t2", "tr", "pr"])
        .policy(skip())
        .endpoint(|e| e.pre_flow = flow("PreFlow", None, &[], &["pr"]))
        .target(endpoint)
        .build();
    let gw = start(spec(vec![proxy])).await;

    let reply = gw.get("/orders").await;

    assert_eq!(reply.header("x-marks"), "t1,tr,pr");
    assert_eq!(backend.hits(), 0);
}

#[tokio::test]
async fn without_the_signal_the_backend_is_called() {
    let backend = Backend::start("b1").await;
    let proxy = proxy("orders", "/orders")
        .policy(set_var("other", SKIP_TO_RESPONSE, "false"))
        .endpoint(|e| e.pre_flow.request = steps(&["other"]))
        .target(target("default", &backend.url()))
        .build();
    let gw = start(spec(vec![proxy])).await;

    assert_eq!(gw.get("/orders").await.body, "b1");
    assert_eq!(backend.hits(), 1);
}
