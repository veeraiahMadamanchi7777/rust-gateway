//! Fault rules: which endpoint handles a fault, in which order its rules
//! are tried, the default rule, and the error response.

mod support;

use gw_bundle::{ProxyEndpoint, TargetEndpoint};
use support::*;

fn rules() -> Vec<gw_bundle::FaultRule> {
    vec![
        fault_rule("top", Some("fault.name = \"Boom\""), &["top"]),
        fault_rule("middle", Some("fault.name = \"Other\""), &["middle"]),
        fault_rule("bottom", Some("fault.name = \"Boom\""), &["bottom"]),
    ]
}

const MARKS: [&str; 5] = ["top", "middle", "bottom", "default", "after"];

/// A proxy whose request PreFlow raises `fault`.
fn failing_in_proxy(fault: &str, edit: impl FnOnce(&mut ProxyEndpoint)) -> gw_bundle::ApiProxy {
    let builder = proxy("f", "/f")
        .marks(&MARKS)
        .policy(fail("fail", fault, 418));
    let builder = builder.endpoint(|e| {
        e.pre_flow.request = steps(&["fail", "after"]);
        e.fault_rules = rules();
    });
    builder.endpoint(edit).build()
}

fn failing_in_target(edit: impl FnOnce(&mut TargetEndpoint)) -> gw_bundle::ApiProxy {
    let mut endpoint = target("default", "http://127.0.0.1:1");
    endpoint.pre_flow.request = steps(&["fail"]);
    endpoint.fault_rules = rules();
    edit(&mut endpoint);
    let builder = proxy("f", "/f")
        .marks(&MARKS)
        .policy(fail("fail", "Boom", 418));
    let builder = builder.endpoint(|e| e.fault_rules = vec![fault_rule("p", None, &["after"])]);
    builder.target(endpoint).build()
}

#[tokio::test]
async fn a_fault_without_rules_sends_the_default_error_body() {
    let proxy = failing_in_proxy("Boom", |e| e.fault_rules.clear());
    let gw = start(spec(vec![proxy])).await;

    let reply = gw.get("/f").await;

    assert_eq!(reply.status, 418);
    assert_eq!(reply.header("content-type"), "application/json");
    let body: serde_json::Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(body["fault"]["faultstring"], "it failed");
    assert_eq!(body["fault"]["detail"]["errorcode"], "test.Boom");
}

#[tokio::test]
async fn a_proxy_endpoint_tries_fault_rules_bottom_to_top() {
    let gw = start(spec(vec![failing_in_proxy("Boom", |_| {})])).await;

    let reply = gw.get("/f").await;

    assert_eq!(reply.status, 418);
    assert_eq!(reply.header("x-marks"), "bottom");
}

#[tokio::test]
async fn a_target_endpoint_tries_fault_rules_top_to_bottom() {
    let gw = start(spec(vec![failing_in_target(|_| {})])).await;

    assert_eq!(gw.get("/f").await.header("x-marks"), "top");
}

#[tokio::test]
async fn the_default_rule_runs_when_no_fault_rule_matched() {
    let with_default = |e: &mut ProxyEndpoint| {
        e.default_fault_rule = Some(default_rule(&["default"], false));
    };
    let gw = start(spec(vec![failing_in_proxy("Unmatched", with_default)])).await;
    assert_eq!(gw.get("/f").await.header("x-marks"), "default");

    let gw = start(spec(vec![failing_in_proxy("Boom", with_default)])).await;
    assert_eq!(gw.get("/f").await.header("x-marks"), "bottom");
}

#[tokio::test]
async fn always_enforce_runs_the_default_rule_after_a_matching_rule() {
    let enforced = |e: &mut ProxyEndpoint| {
        e.default_fault_rule = Some(default_rule(&["default"], true));
    };
    let gw = start(spec(vec![failing_in_proxy("Boom", enforced)])).await;

    assert_eq!(gw.get("/f").await.header("x-marks"), "bottom,default");
}

#[tokio::test]
async fn a_fault_rule_without_a_condition_always_matches() {
    let unconditional = |e: &mut TargetEndpoint| {
        e.fault_rules.insert(0, fault_rule("any", None, &["after"]));
    };
    let gw = start(spec(vec![failing_in_target(unconditional)])).await;

    assert_eq!(gw.get("/f").await.header("x-marks"), "after");
}

#[tokio::test]
async fn a_faults_own_response_replaces_the_default_body() {
    let mut raise = fail("fail", "Boom", 409);
    raise.config.children.push(node("Body", "custom body"));
    let proxy = proxy("f", "/f")
        .policy(raise)
        .endpoint(|e| e.pre_flow.request = steps(&["fail"]));
    let gw = start(spec(vec![proxy.build()])).await;

    let reply = gw.get("/f").await;

    assert_eq!(reply.status, 409);
    assert_eq!(reply.body, "custom body");
}

#[tokio::test]
async fn error_variables_are_set_for_the_fault_rules() {
    let vars = [
        "fault.name",
        "error.message",
        "error.status.code",
        "error.state",
    ];
    let proxy = proxy("f", "/f")
        .policy(fail("fail", "Boom", 418))
        .policy(show("show", &vars))
        .endpoint(|e| {
            e.pre_flow.request = steps(&["fail"]);
            e.fault_rules = vec![fault_rule("r", None, &["show"])];
        });
    let gw = start(spec(vec![proxy.build()])).await;

    let reply = gw.get("/f").await;

    assert_eq!(reply.header("x-var-fault.name"), "Boom");
    assert_eq!(reply.header("x-var-error.message"), "it failed");
    assert_eq!(reply.header("x-var-error.status.code"), "418");
    assert_eq!(reply.header("x-var-error.state"), "PROXY_REQ_FLOW");
}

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
