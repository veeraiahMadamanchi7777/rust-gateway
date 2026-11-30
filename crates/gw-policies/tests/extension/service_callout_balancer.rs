//! ServiceCallout over a `<LoadBalancer>` and a `<LocalTargetConnection>`.
//! The page shows RoundRobin with two servers; the other elements follow
//! Apigee's load balancing reference
//! (`deploy/load-balancing-across-backend-servers`).

use crate::medext_support::fakes::Fakes;
use crate::medext_support::{try_build, var};
use gw_core::ports::{EntityKind, Scope};
use gw_core::{Policy, Variables};
use serde_json::json;
use std::sync::Arc;

fn seed(fakes: &Fakes, name: &str, host: &str) {
    let body = json!({"name": name, "host": host, "port": 8080, "isEnabled": true});
    let scope = Scope::Environment("test".into());
    fakes.seed(scope, EntityKind::TargetServer, name, body);
}

fn fakes() -> Fakes {
    let fakes = Fakes::default();
    seed(&fakes, "a", "a.example.com");
    seed(&fakes, "b", "b.example.com");
    seed(&fakes, "c", "c.example.com");
    fakes
}

fn balanced(load_balancer: &str) -> Arc<dyn Policy> {
    let xml = format!(
        "<ServiceCallout name=\"SC\"><Response>r</Response><HTTPTargetConnection>\
         <LoadBalancer>{load_balancer}</LoadBalancer><Path>/get</Path>\
         </HTTPTargetConnection></ServiceCallout>"
    );
    try_build(&xml).unwrap_or_else(|e| panic!("{e}"))
}

/// The hosts called, in order, over `calls` executions.
async fn hosts(fakes: &Fakes, policy: &Arc<dyn Policy>, calls: usize) -> String {
    for _ in 0..calls {
        let _ = policy.execute(&mut fakes.ctx()).await;
    }
    let sent = fakes.http.sent.lock().unwrap();
    let host = |url: &str| url["http://".len()..].chars().next().unwrap();
    sent.iter().map(|r| host(&r.url)).collect()
}

#[tokio::test]
async fn round_robin_is_the_default_and_takes_the_servers_in_turn() {
    let fakes = fakes();
    let policy = balanced("<Server name=\"a\"/><Server name=\"b\"/><Server name=\"c\"/>");
    assert_eq!(hosts(&fakes, &policy, 5).await, "abcab");
    let sent = fakes.http.sent.lock().unwrap();
    assert_eq!(sent[0].url, "http://a.example.com:8080/get");
}

#[tokio::test]
async fn weighted_sends_calls_in_proportion_to_the_weights() {
    let fakes = fakes();
    let servers = "<Algorithm>Weighted</Algorithm>\
        <Server name=\"a\"><Weight>3</Weight></Server><Server name=\"b\"><Weight>1</Weight></Server>";
    let policy = balanced(servers);
    assert_eq!(hosts(&fakes, &policy, 8).await, "aaabaaab");
}

#[tokio::test]
async fn a_server_that_cannot_be_reached_is_retried_on_the_next_one() {
    let fakes = fakes();
    fakes.http.down.lock().unwrap().push("a.example".into());
    let policy = balanced("<Server name=\"a\"/><Server name=\"b\"/>");
    let mut ctx = fakes.ctx();
    policy.execute(&mut ctx).await.unwrap();
    assert_eq!(hosts(&fakes, &policy, 0).await, "ab");
    assert_eq!(var(&ctx, "r.status.code").as_deref(), Some("200"));
}

#[tokio::test]
async fn retry_enabled_false_fails_on_the_first_unreachable_server() {
    let fakes = fakes();
    fakes.http.down.lock().unwrap().push("a.example".into());
    let policy =
        balanced("<Server name=\"a\"/><Server name=\"b\"/><RetryEnabled>false</RetryEnabled>");
    let fault = policy.execute(&mut fakes.ctx()).await.unwrap_err();
    assert_eq!(fault.code, "steps.servicecallout.ExecutionFailed");
    assert_eq!(hosts(&fakes, &policy, 0).await, "a");
}

#[tokio::test]
async fn max_failures_takes_a_server_out_and_the_fallback_serves_when_none_is_left() {
    let fakes = fakes();
    fakes.http.down.lock().unwrap().push("a.example".into());
    let servers = "<Server name=\"a\"/>\
        <Server name=\"c\"><IsFallback>true</IsFallback></Server><MaxFailures>2</MaxFailures>";
    let policy = balanced(servers);
    // Two failed calls to `a` (the fallback is not a retry candidate while
    // `a` is in the rotation), then only the fallback.
    assert_eq!(hosts(&fakes, &policy, 4).await, "aacc");
}

#[tokio::test]
async fn a_disabled_server_is_skipped() {
    let fakes = fakes();
    let servers = "<Server name=\"a\"><IsEnabled>false</IsEnabled></Server><Server name=\"b\"/>";
    assert_eq!(hosts(&fakes, &balanced(servers), 3).await, "bbb");
}

#[tokio::test]
async fn an_undefined_target_server_fails_the_call_by_name() {
    let fakes = fakes();
    let policy = balanced("<Server name=\"nowhere\"/>");
    let fault = policy.execute(&mut fakes.ctx()).await.unwrap_err();
    assert_eq!(fault.code, "steps.servicecallout.ExecutionFailed");
    assert!(fault.message.contains("nowhere"), "{}", fault.message);
}

#[test]
fn an_unknown_algorithm_or_an_empty_balancer_is_refused() {
    let xml = |lb: &str| {
        format!("<ServiceCallout name=\"SC\"><HTTPTargetConnection><LoadBalancer>{lb}</LoadBalancer></HTTPTargetConnection></ServiceCallout>")
    };
    let error = |lb: &str| try_build(&xml(lb)).err().expect("refused").to_string();
    assert!(error("<Algorithm>Random</Algorithm><Server name=\"a\"/>").contains("Algorithm"));
    assert!(error("<Algorithm>RoundRobin</Algorithm>").contains("Server"));
}

#[tokio::test]
async fn a_local_connection_needs_an_invoker_that_knows_the_proxies() {
    let fakes = fakes();
    let xml = "<ServiceCallout name=\"SC\"><Response>r</Response><LocalTargetConnection>\
        <APIProxy>data-manager</APIProxy></LocalTargetConnection></ServiceCallout>";
    let policy = try_build(xml).unwrap();
    let mut ctx = fakes.ctx();
    let fault = policy.execute(&mut ctx).await.unwrap_err();
    assert_eq!(fault.code, "steps.servicecallout.ExecutionFailed");
    assert_eq!(ctx.get("servicecallout.SC.failed"), Some(true.into()));
    assert!(
        fakes.http.sent.lock().unwrap().is_empty(),
        "no network call"
    );
}
