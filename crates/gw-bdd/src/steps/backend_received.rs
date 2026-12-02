//! What the mock backend received. Steps about "a request" look at the
//! last one.

use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::then;
use gw_core::Message;

async fn last(world: &mut GatewayWorld) -> Message {
    let seen = world.gw().await.backend.last_request();
    seen.expect("the backend received no request")
}

#[then(regex = r"^the backend received (\d+) requests?$")]
async fn count(world: &mut GatewayWorld, expected: usize) {
    let seen = world.gw().await.backend.requests();
    let paths: Vec<&str> = seen.iter().map(|r| r.path.as_str()).collect();
    assert_eq!(seen.len(), expected, "requests received: {paths:?}");
}

#[then(expr = "the backend received a {word} request")]
async fn received_verb(world: &mut GatewayWorld, verb: String) {
    assert_eq!(last(world).await.verb, verb);
}

#[then(regex = r"^the backend received an (HTTP/\d\.\d) request$")]
async fn received_version(world: &mut GatewayWorld, version: String) {
    let seen = world.gw().await.backend.last_version();
    assert_eq!(seen.as_deref(), Some(version.as_str()));
}

#[then(expr = "the backend received a request with path {string}")]
async fn received_path(world: &mut GatewayWorld, path: String) {
    assert_eq!(last(world).await.path, world.expand(&path));
}

#[then(expr = "the backend received a request with header {string} equal to {string}")]
async fn header(world: &mut GatewayWorld, name: String, value: String) {
    let request = last(world).await;
    assert_eq!(
        request.headers.get(&name),
        Some(world.expand(&value).as_str())
    );
}

#[then(expr = "the backend received a request without the header {string}")]
async fn no_header(world: &mut GatewayWorld, name: String) {
    let request = last(world).await;
    assert_eq!(request.headers.get(&name), None, "header {name}");
}

#[then(expr = "the backend received a request with query parameter {string} equal to {string}")]
async fn query(world: &mut GatewayWorld, name: String, value: String) {
    let request = last(world).await;
    assert_eq!(
        request.query_param(&name),
        Some(world.expand(&value).as_str())
    );
}

#[then(expr = "the backend received a request without the query parameter {string}")]
async fn no_query(world: &mut GatewayWorld, name: String) {
    let request = last(world).await;
    assert_eq!(
        request.query_param(&name),
        None,
        "query: {:?}",
        request.query
    );
}

#[then("the backend received a request with the body:")]
async fn body(world: &mut GatewayWorld, step: &Step) {
    let expected = world.docstring(step);
    assert_eq!(last(world).await.content().trim(), expected.trim());
}

/// The URL as the bundle named it, before it was sent to the mock backend.
#[then(expr = "the gateway called the URL {string}")]
async fn called(world: &mut GatewayWorld, url: String) {
    let url = world.expand(&url);
    let called = world.gw().await.route.called();
    assert!(called.contains(&url), "`{url}` is not among {called:?}");
}

/// How many times the gateway called one URL, as the bundle named it.
#[then(expr = "the gateway called the URL {string} {int} times")]
async fn called_times(world: &mut GatewayWorld, url: String, times: usize) {
    let called = world.gw().await.route.called();
    let count = called.iter().filter(|c| **c == url).count();
    assert_eq!(count, times, "calls: {called:?}");
}
