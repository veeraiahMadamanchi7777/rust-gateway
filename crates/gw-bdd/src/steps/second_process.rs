//! A second gateway process on the same data directory (file stores).
//! After it changes something, the step returns once the first gateway
//! serves the change.

use crate::harness::repo_path;
use crate::{GatewayWorld, Second};
use cucumber::gherkin::Step;
use cucumber::{given, when};
use reqwest::Method;
use serde_json::Value;

#[given("a second gateway process on the same data directory")]
async fn start(world: &mut GatewayWorld) {
    let second = Second::start(world.gw().await).await;
    world.second = Some(second);
}

async fn call(world: &mut GatewayWorld, verb: &str, path: &str, body: Option<Value>) {
    let method = Method::from_bytes(verb.as_bytes()).expect("an HTTP verb");
    let path = world.expand(path);
    let before = world.gw().await.instance.progress.published();
    let second = world
        .second
        .as_ref()
        .expect("no second process was started");
    let reply = second.mgmt.call(method, &path, body.as_ref()).await;
    let reply = reply.expect("the second management API answers");
    if (200..300).contains(&reply.0) {
        world.gw().await.hears_change(before).await;
    }
    world.management = Some(reply);
}

#[when(regex = r"^the second process calls the management API (POST|PUT|PATCH|DELETE) (\S+)$")]
async fn call_plain(world: &mut GatewayWorld, verb: String, path: String) {
    call(world, &verb, &path, None).await;
}

#[when(
    regex = r"^the second process calls the management API (POST|PUT|PATCH|DELETE) (\S+) with body:$"
)]
async fn call_with_body(world: &mut GatewayWorld, verb: String, path: String, step: &Step) {
    let text = world.docstring(step);
    let body = serde_json::from_str(&text).expect("the body is JSON");
    call(world, &verb, &path, Some(body)).await;
}

#[when(expr = "the second process deploys the Apigee bundle {string} to {string}")]
async fn deploy(world: &mut GatewayWorld, path: String, env: String) {
    let before = world.gw().await.instance.progress.published();
    let second = world
        .second
        .as_ref()
        .expect("no second process was started");
    let args = gateway::deploy::Args {
        path: repo_path(&path),
        env,
        name: None,
        config: None,
        profile: None,
        target: crate::harness::target(&second.instance),
    };
    let outcome = gateway::deploy::deploy(&args).await;
    outcome.expect("the second process deploys the bundle");
    world.gw().await.hears_change(before).await;
}
