//! Flows run in Apigee's documented order, proven by a header every test
//! policy appends its name to.

mod support;

use gw_bundle::{ProxyEndpoint, TargetEndpoint};
use std::time::Duration;
use support::*;

const PROXY_REQUEST: &str = "p-pre-req,p-flow-req,p-post-req";
const TARGET_REQUEST: &str = "t-pre-req,t-flow-req,t-post-req";
const TARGET_RESPONSE: &str = "t-pre-resp,t-flow-resp,t-post-resp";
const PROXY_RESPONSE: &str = "p-pre-resp,p-flow-resp,p-post-resp";

fn proxy_flows(endpoint: &mut ProxyEndpoint) {
    endpoint.pre_flow = flow("PreFlow", None, &["p-pre-req"], &["p-pre-resp"]);
    endpoint.flows = vec![
        flow(
            "no",
            Some("request.verb = \"DELETE\""),
            &["never"],
            &["never"],
        ),
        flow(
            "yes",
            Some("proxy.pathsuffix MatchesPath \"/items\""),
            &["p-flow-req"],
            &["p-flow-resp"],
        ),
        flow("also", None, &["never"], &["never"]),
    ];
    endpoint.post_flow = flow("PostFlow", None, &["p-post-req"], &["p-post-resp"]);
}

fn target_flows(url: &str) -> TargetEndpoint {
    TargetEndpoint {
        pre_flow: flow("PreFlow", None, &["t-pre-req"], &["t-pre-resp"]),
        flows: vec![flow("only", None, &["t-flow-req"], &["t-flow-resp"])],
        post_flow: flow("PostFlow", None, &["t-post-req"], &["t-post-resp"]),
        ..target("default", url)
    }
}

fn all_marks() -> Vec<&'static str> {
    let all = [
        PROXY_REQUEST,
        TARGET_REQUEST,
        TARGET_RESPONSE,
        PROXY_RESPONSE,
        "never",
    ];
    all.iter().flat_map(|group| group.split(',')).collect()
}

#[tokio::test]
async fn request_and_response_flows_run_in_documented_order() {
    let backend = Backend::start("b1").await;
    let proxy = proxy("orders", "/orders")
        .marks(&all_marks())
        .endpoint(proxy_flows)
        .target(target_flows(&backend.url()))
        .build();
    let gw = start(spec(vec![proxy])).await;

    let reply = gw.get("/orders/items").await;

    assert_eq!(reply.status, 200);
    assert_eq!(reply.body, "b1");
    let before_backend = format!("{PROXY_REQUEST},{TARGET_REQUEST}");
    assert_eq!(reply.header("x-seen-marks"), before_backend);
    let everything = format!("{before_backend},{TARGET_RESPONSE},{PROXY_RESPONSE}");
    assert_eq!(reply.header("x-marks"), everything);
}

#[tokio::test]
async fn post_client_flow_runs_after_the_response_is_sent() {
    let backend = Backend::start("b1").await;
    let proxy = proxy("orders", "/orders")
        .policy(record("log", "post-client"))
        .endpoint(|e| e.post_client_flow = flow("PostClientFlow", None, &[], &["log"]))
        .target(target("default", &backend.url()))
        .build();
    let gw = start(spec(vec![proxy])).await;

    assert_eq!(gw.get("/orders").await.status, 200);

    for _ in 0..50 {
        if !policies::recorded("post-client").is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(policies::recorded("post-client"), vec![":200".to_string()]);
}

#[tokio::test]
async fn a_disabled_step_and_a_false_condition_are_skipped() {
    let backend = Backend::start("b1").await;
    let mut off = mark("off");
    off.enabled = false;
    let proxy = proxy("orders", "/orders")
        .marks(&["a", "b", "c"])
        .policy(off)
        .endpoint(|e| {
            e.pre_flow.request = vec![
                step("a"),
                step("off"),
                step_if("b", "1 = 2"),
                step_if("c", "1 = 1"),
            ];
        })
        .target(target("default", &backend.url()))
        .build();
    let gw = start(spec(vec![proxy])).await;

    assert_eq!(gw.get("/orders").await.header("x-seen-marks"), "a,c");
}

#[tokio::test]
async fn continue_on_error_lets_the_flow_go_on() {
    let backend = Backend::start("b1").await;
    let mut soft = fail("soft", "Soft", 500);
    soft.continue_on_error = true;
    let proxy = proxy("orders", "/orders")
        .marks(&["a", "b"])
        .policy(soft)
        .endpoint(|e| e.pre_flow.request = steps(&["a", "soft", "b"]))
        .target(target("default", &backend.url()))
        .build();
    let gw = start(spec(vec![proxy])).await;

    let reply = gw.get("/orders").await;

    assert_eq!(reply.status, 200);
    assert_eq!(reply.header("x-seen-marks"), "a,b");
}
