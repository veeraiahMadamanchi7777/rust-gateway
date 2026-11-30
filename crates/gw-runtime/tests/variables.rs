//! The flow variables the runtime sets.

mod support;

use support::*;

const VARS: [&str; 18] = [
    "proxy.basepath",
    "proxy.pathsuffix",
    "proxy.name",
    "proxy.url",
    "target.url",
    "target.name",
    "route.name",
    "route.target",
    "client.ip",
    "client.host",
    "messageid",
    "system.timestamp",
    "system.time",
    "organization.name",
    "environment.name",
    "apiproxy.name",
    "apiproxy.revision",
    "current.flow.name",
];

async fn reply_with_variables() -> (Reply, String) {
    let backend = Backend::start("b").await;
    let proxy = proxy("orders", "/v1/orders")
        .policy(show("show", &VARS))
        .policy(show(
            "show-request",
            &[
                "request.verb",
                "request.queryparam.id",
                "response.status.code",
            ],
        ))
        .endpoint(|e| e.post_flow.response = steps(&["show", "show-request"]))
        .target(target("backend", &backend.url()))
        .build();
    let gw = start(spec(vec![proxy])).await;
    let reply = gw.get("/v1/orders/items/7?id=9").await;
    (reply, format!("{}|{}", gw.addr, backend.url()))
}

#[tokio::test]
async fn proxy_target_and_route_variables() {
    let (reply, addresses) = reply_with_variables().await;
    let (gateway, backend) = addresses.split_once('|').unwrap();
    let var = |name: &str| reply.header(&format!("x-var-{name}")).to_string();

    assert_eq!(var("proxy.basepath"), "/v1/orders");
    assert_eq!(var("proxy.pathsuffix"), "/items/7");
    assert_eq!(var("proxy.name"), "default");
    assert_eq!(
        var("proxy.url"),
        format!("http://{gateway}/v1/orders/items/7?id=9")
    );
    assert_eq!(var("target.url"), format!("{backend}/items/7?id=9"));
    assert_eq!(var("target.name"), "backend");
    assert_eq!(var("route.name"), "backend");
    assert_eq!(var("route.target"), "backend");
    assert_eq!(var("current.flow.name"), "PostFlow");
}

#[tokio::test]
async fn identity_client_and_system_variables() {
    let (reply, _) = reply_with_variables().await;
    let var = |name: &str| reply.header(&format!("x-var-{name}")).to_string();

    assert_eq!(var("organization.name"), "acme");
    assert_eq!(var("environment.name"), "test");
    assert_eq!(var("apiproxy.name"), "orders");
    assert_eq!(var("apiproxy.revision"), "1");
    assert_eq!(var("client.ip"), "127.0.0.1");
    assert_eq!(var("client.host"), "127.0.0.1");
    assert!(
        var("messageid").len() >= 16,
        "messageid: {}",
        var("messageid")
    );
    let millis: u64 = var("system.timestamp").parse().expect("milliseconds");
    assert!(millis > 1_600_000_000_000);
    assert!(
        var("system.time").ends_with("GMT"),
        "system.time: {}",
        var("system.time")
    );
}

#[tokio::test]
async fn request_and_response_variables_come_from_the_context() {
    let (reply, _) = reply_with_variables().await;

    assert_eq!(reply.header("x-var-request.verb"), "GET");
    assert_eq!(reply.header("x-var-request.queryparam.id"), "9");
    assert_eq!(reply.header("x-var-response.status.code"), "200");
}

#[tokio::test]
async fn a_policy_that_sets_target_url_decides_where_the_call_goes() {
    let (configured, chosen) = (
        Backend::start("configured").await,
        Backend::start("chosen").await,
    );
    let override_url = format!("{}/elsewhere", chosen.url());
    let mut endpoint = target("default", &configured.url());
    endpoint.pre_flow.request = steps(&["set"]);
    let proxy = proxy("o", "/o")
        .policy(set_var("set", "target.url", &override_url))
        .target(endpoint);
    let gw = start(spec(vec![proxy.build()])).await;

    let reply = gw.get("/o/ignored").await;

    assert_eq!(reply.body, "chosen");
    assert_eq!(reply.header("x-seen-uri"), "/elsewhere");
}
