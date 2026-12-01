//! Management calls made with a token other than the harness's admin
//! token (see `management_tokens.feature`).

use crate::harness::repo_path;
use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{then, when};
use gateway::client::MgmtClient;
use reqwest::Method;
use serde_json::Value;

async fn call(world: &mut GatewayWorld, verb: &str, path: &str, token: &str, body: Option<Value>) {
    let method = Method::from_bytes(verb.as_bytes()).expect("an HTTP verb");
    let (path, token) = (world.expand(path), world.expand(token));
    let gw = world.gw().await;
    let mut target = gw.target();
    target.token = token;
    let client = MgmtClient::new(&target);
    let reply = client.call(method, &path, body.as_ref());
    let reply = reply.await.expect("the management API answers");
    gw.instance.progress.settle().await;
    world.management = Some(reply);
}

#[when(
    regex = r#"^I call the management API (GET|POST|PUT|PATCH|DELETE) (\S+) with the token "([^"]*)"$"#
)]
async fn call_plain(world: &mut GatewayWorld, verb: String, path: String, token: String) {
    call(world, &verb, &path, &token, None).await;
}

#[when(
    regex = r#"^I call the management API (GET|POST|PUT|PATCH|DELETE) (\S+) with the token "([^"]*)" and body:$"#
)]
async fn call_with_body(
    world: &mut GatewayWorld,
    verb: String,
    path: String,
    token: String,
    step: &Step,
) {
    let text = world.docstring(step);
    let body = serde_json::from_str(&text).expect("the body is JSON");
    call(world, &verb, &path, &token, Some(body)).await;
}

/// The `token` field of the last management reply, kept as `${name}`.
#[then(expr = "the management API token is kept as {string}")]
fn keep_token(world: &mut GatewayWorld, name: String) {
    let (_, body) = world.management.as_ref().expect("no management call yet");
    let token = body["token"].as_str().expect("the reply has a token");
    world.vars.insert(name, token.to_string());
}

#[when(expr = "I deploy the Apigee bundle {string} to {string} with the token {string}")]
async fn deploy_with(world: &mut GatewayWorld, path: String, env: String, token: String) {
    let token = world.expand(&token);
    let gw = world.gw().await;
    let mut target = gw.target();
    target.token = token;
    let args = gateway::deploy::Args {
        path: repo_path(&path),
        env,
        name: None,
        config: None,
        profile: None,
        target,
    };
    let outcome = gateway::deploy::deploy(&args).await;
    gw.instance.progress.settle().await;
    world.deployment = Some(outcome);
}
