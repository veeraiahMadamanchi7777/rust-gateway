//! Shared flows called from a policy, and the four flow hooks.

mod support;

use gw_bundle::ProxyEndpoint;
use gw_runtime::FlowHooks;
use support::*;

fn hook_flows() -> Vec<gw_bundle::SharedFlowBundle> {
    let names = ["pre-proxy", "pre-target", "post-target", "post-proxy"];
    names
        .iter()
        .map(|name| shared_flow(name, vec![mark(name)]))
        .collect()
}

fn marked_proxy(backend: &Backend) -> gw_bundle::ApiProxy {
    let mut endpoint = target("default", &backend.url());
    endpoint.pre_flow = flow("PreFlow", None, &["t-req"], &["t-resp"]);
    let flows = |e: &mut ProxyEndpoint| e.pre_flow = flow("PreFlow", None, &["p-req"], &["p-resp"]);
    let builder = proxy("h", "/h").marks(&["p-req", "p-resp", "t-req", "t-resp"]);
    builder.endpoint(flows).target(endpoint).build()
}

#[tokio::test]
async fn the_four_flow_hooks_run_around_the_proxy_and_target_flows() {
    let backend = Backend::start("b").await;
    let mut spec = spec(vec![marked_proxy(&backend)]);
    spec.environments[0].shared_flows = hook_flows();
    spec.environments[0].flow_hooks = FlowHooks {
        pre_proxy: Some("pre-proxy".to_string()),
        pre_target: Some("pre-target".to_string()),
        post_target: Some("post-target".to_string()),
        post_proxy: Some("post-proxy".to_string()),
    };
    let gw = start(spec).await;

    let reply = gw.get("/h").await;

    assert_eq!(
        reply.header("x-seen-marks"),
        "pre-proxy,p-req,pre-target,t-req"
    );
    let all = "pre-proxy,p-req,pre-target,t-req,t-resp,post-target,p-resp,post-proxy";
    assert_eq!(reply.header("x-marks"), all);
}

#[tokio::test]
async fn a_hook_is_attached_per_environment() {
    let backend = Backend::start("b").await;
    let mut spec = spec(vec![marked_proxy(&backend)]);
    spec.environments[0].shared_flows = hook_flows();
    spec.environments[0].flow_hooks.pre_proxy = Some("pre-proxy".to_string());
    let gw = start(spec).await;

    assert_eq!(
        gw.get("/h").await.header("x-seen-marks"),
        "pre-proxy,p-req,t-req"
    );
}

#[tokio::test]
async fn a_policy_calls_a_shared_flow_through_the_flow_invoker() {
    let backend = Backend::start("b").await;
    let proxy = proxy("c", "/c")
        .marks(&["before", "after"])
        .policy(call_flow("callout", "common"))
        .endpoint(|e| e.pre_flow.request = steps(&["before", "callout", "after"]))
        .target(target("default", &backend.url()))
        .build();
    let mut spec = spec(vec![proxy]);
    spec.environments[0].shared_flows = vec![shared_flow("common", vec![mark("s1"), mark("s2")])];
    let gw = start(spec).await;

    assert_eq!(
        gw.get("/c").await.header("x-seen-marks"),
        "before,s1,s2,after"
    );
}

#[tokio::test]
async fn a_fault_in_a_hook_is_handled_by_the_proxy_endpoint() {
    let mut spec = spec(vec![proxy("c", "/c")
        .marks(&["rule"])
        .endpoint(|e| {
            e.fault_rules = vec![fault_rule("r", Some("fault.name = \"Denied\""), &["rule"])]
        })
        .build()]);
    spec.environments[0].shared_flows =
        vec![shared_flow("guard", vec![fail("deny", "Denied", 403)])];
    spec.environments[0].flow_hooks.pre_proxy = Some("guard".to_string());
    let gw = start(spec).await;

    let reply = gw.get("/c").await;

    assert_eq!(reply.status, 403);
    assert_eq!(reply.header("x-marks"), "rule");
}

#[tokio::test]
async fn calling_a_shared_flow_that_is_not_deployed_is_a_fault() {
    let proxy = proxy("c", "/c")
        .policy(call_flow("callout", "missing"))
        .endpoint(|e| e.pre_flow.request = steps(&["callout"]))
        .build();
    let gw = start(spec(vec![proxy])).await;

    let reply = gw.get("/c").await;

    assert_eq!(reply.status, 500);
    assert!(reply.body.contains("Shared flow missing is not deployed"));
}

#[tokio::test]
async fn a_local_target_connection_chains_to_another_proxy() {
    let backend = Backend::start("inner-backend").await;
    let inner = proxy("inner", "/inner")
        .marks(&["inner"])
        .endpoint(|e| e.pre_flow.request = steps(&["inner"]))
        .target(target("default", &backend.url()))
        .build();
    let local = parent("LocalTargetConnection", vec![node("APIProxy", "inner")]);
    let mut endpoint = target("default", "unused");
    endpoint.connection = gw_bundle::TargetConnection::Local(local);
    let outer = proxy("outer", "/outer")
        .marks(&["outer"])
        .endpoint(|e| e.pre_flow.request = steps(&["outer"]))
        .target(endpoint)
        .build();
    let gw = start(spec(vec![inner, outer])).await;

    let reply = gw.get("/outer/items").await;

    assert_eq!(reply.body, "inner-backend");
    // The chained proxy starts a context of its own, so it marks afresh.
    assert_eq!(reply.header("x-seen-marks"), "inner");
    assert_eq!(reply.header("x-seen-uri"), "/items");
    assert_eq!(backend.hits(), 1);
}
