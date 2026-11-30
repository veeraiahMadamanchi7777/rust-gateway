//! Environment group by Host header, proxy by longest base path, route
//! rules in order, null routes and direct URLs.

mod support;

use gw_bundle::RouteTarget;
use gw_runtime::EnvGroup;
use support::*;

fn to(name: &str, base_path: &str, backend: &Backend) -> gw_bundle::ApiProxy {
    proxy(name, base_path)
        .target(target("default", &backend.url()))
        .build()
}

#[tokio::test]
async fn the_longest_matching_base_path_wins() {
    let (short, long) = (Backend::start("short").await, Backend::start("long").await);
    let proxies = vec![to("a", "/v1", &short), to("b", "/v1/orders", &long)];
    let gw = start(spec(proxies)).await;

    assert_eq!(gw.get("/v1/orders/7").await.body, "long");
    assert_eq!(gw.get("/v1/orders").await.body, "long");
    assert_eq!(gw.get("/v1/ordersX").await.body, "short");
    assert_eq!(gw.get("/v1/customers").await.body, "short");
}

#[tokio::test]
async fn a_wildcard_in_the_base_path_matches_one_segment() {
    let backend = Backend::start("members").await;
    let gw = start(spec(vec![to("m", "/team/*/members", &backend)])).await;

    let reply = gw.get("/team/blue/members/42?x=1").await;

    assert_eq!(reply.body, "members");
    assert_eq!(reply.header("x-seen-uri"), "/42?x=1");
    assert_eq!(gw.get("/team/members").await.status, 404);
}

#[tokio::test]
async fn an_unknown_path_or_host_is_a_404_fault() {
    let backend = Backend::start("b").await;
    let gw = start(spec(vec![to("a", "/v1", &backend)])).await;

    let reply = gw.get("/nothing").await;

    assert_eq!(reply.status, 404);
    assert!(reply
        .body
        .contains("messaging.adaptors.http.flow.ApplicationNotFound"));
    assert!(reply.body.contains("Unable to identify proxy for host"));
    let other_host = call("GET", &gw.url("/v1"), &[("host", "other.example.com")]).await;
    assert_eq!(other_host.status, 404);
}

#[tokio::test]
async fn the_host_header_selects_the_environment_group() {
    let (test, prod) = (Backend::start("test").await, Backend::start("prod").await);
    let mut both = spec(vec![to("a", "/v1", &test)]);
    let mut prod_env = spec(vec![to("a", "/v1", &prod)]).environments.remove(0);
    prod_env.name = "prod".to_string();
    both.environments.push(prod_env);
    both.env_groups.push(EnvGroup {
        name: "prod".to_string(),
        hostnames: vec!["api.example.com".to_string()],
        environments: vec!["prod".to_string()],
    });
    let gw = start(both).await;

    let reply = call("GET", &gw.url("/v1"), &[("host", "API.example.com:8443")]).await;

    assert_eq!(reply.body, "prod");
    assert_eq!(gw.get("/v1").await.body, "test");
}

#[tokio::test]
async fn the_first_route_rule_whose_condition_holds_is_used() {
    let (one, two) = (Backend::start("one").await, Backend::start("two").await);
    let proxy = proxy("r", "/r")
        .route(route(
            "first",
            Some("request.header.x-pick = \"one\""),
            to_endpoint("one"),
        ))
        .route(route("second", None, to_endpoint("two")))
        .route(route("third", None, to_endpoint("one")));
    let mut proxy = proxy.build();
    proxy.target_endpoints = vec![target("one", &one.url()), target("two", &two.url())];
    let gw = start(spec(vec![proxy])).await;

    let picked = call("GET", &gw.url("/r"), &[("x-pick", "one")]).await;

    assert_eq!(picked.body, "one");
    assert_eq!(gw.get("/r").await.body, "two");
}

#[tokio::test]
async fn a_null_route_makes_no_backend_call_and_still_runs_response_flows() {
    let backend = Backend::start("b").await;
    let proxy = proxy("n", "/n")
        .marks(&["req", "resp"])
        .endpoint(|e| e.pre_flow = flow("PreFlow", None, &["req"], &["resp"]))
        .route(route(
            "none",
            Some("request.verb = \"GET\""),
            RouteTarget::Null,
        ))
        .target(target("default", &backend.url()))
        .build();
    let gw = start(spec(vec![proxy])).await;

    let reply = gw.get("/n").await;

    assert_eq!(reply.status, 200);
    assert_eq!(reply.header("x-marks"), "req,resp");
    assert_eq!(backend.hits(), 0);
    assert_eq!(call("POST", &gw.url("/n"), &[]).await.body, "b");
}

#[tokio::test]
async fn a_route_rule_url_is_called_directly() {
    let backend = Backend::start("direct").await;
    let url = format!("{}/fixed", backend.url());
    let proxy = proxy("u", "/u")
        .route(route("url", None, RouteTarget::Url(url)))
        .build();
    let gw = start(spec(vec![proxy])).await;

    let reply = gw.get("/u/more?a=b").await;

    assert_eq!(reply.body, "direct");
    assert_eq!(reply.header("x-seen-uri"), "/fixed/more?a=b");
}
