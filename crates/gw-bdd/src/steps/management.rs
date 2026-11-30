//! Calls to the management API. Paths are relative to
//! `/v1/organizations/acme`, such as `/apiproducts` or
//! `/environments/test/targetservers`.

use crate::json::{at, shown};
use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{then, when};
use reqwest::Method;
use serde_json::Value;

async fn call(world: &mut GatewayWorld, verb: &str, path: &str, body: Option<Value>) {
    let method = Method::from_bytes(verb.as_bytes()).expect("an HTTP verb");
    let path = world.expand(path);
    let reply = world.gw().await.admin(method, &path, body.as_ref()).await;
    world.management = Some(reply);
}

#[when(regex = r"^I call the management API (GET|POST|PUT|PATCH|DELETE) (\S+)$")]
async fn call_plain(world: &mut GatewayWorld, verb: String, path: String) {
    call(world, &verb, &path, None).await;
}

#[when(
    regex = r"^I call the management API (GET|POST|PUT|PATCH|DELETE) (\S+) with (?:the )?body:$"
)]
async fn call_with_body(world: &mut GatewayWorld, verb: String, path: String, step: &Step) {
    let text = world.docstring(step);
    let body = serde_json::from_str(&text).expect("the body is JSON");
    call(world, &verb, &path, Some(body)).await;
}

fn reply(world: &GatewayWorld) -> &(u16, Value) {
    let reply = world.management.as_ref();
    reply.expect("the management API was not called yet")
}

#[then(expr = "the management API status is {int}")]
fn api_status(world: &mut GatewayWorld, status: u16) {
    let (found, body) = reply(world);
    assert_eq!(*found, status, "body: {body}");
}

#[then(expr = "the management API JSON at {string} is {string}")]
fn json_path(world: &mut GatewayWorld, path: String, expected: String) {
    let (_, body) = reply(world);
    assert_eq!(shown(at(body, &path)), world.expand(&expected), "{body}");
}
