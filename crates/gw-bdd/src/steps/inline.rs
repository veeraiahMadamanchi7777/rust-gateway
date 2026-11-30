//! Apigee XML written inside the scenario, so a scenario shows the
//! configuration it is about. The XML is deployed as written.

use super::bundles::deploy;
use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, when};

/// Filed by its root element: a policy, a `ProxyEndpoint`, a
/// `TargetEndpoint`, a `SharedFlow` or the bundle descriptor.
#[given(regex = r"^this (?:Apigee|policy|proxy|proxy endpoint|target endpoint|shared flow) XML:$")]
fn this_xml(world: &mut GatewayWorld, step: &Step) {
    let xml = world.docstring(step);
    world.inline.add_xml(&xml);
}

#[given(expr = "the resource file {string}:")]
fn resource_file(world: &mut GatewayWorld, path: String, step: &Step) {
    let text = world.docstring(step);
    world.inline.files.insert(format!("resources/{path}"), text);
}

#[given(expr = "a proxy {string} with base path {string} that runs {string} on the request")]
fn proxy_request(world: &mut GatewayWorld, name: String, base: String, request: String) {
    world.inline.pass_through(&name, &base, &request, "");
}

#[given(
    expr = "a proxy {string} with base path {string} that runs {string} on the request and {string} on the response"
)]
fn proxy_both(world: &mut GatewayWorld, name: String, base: String, req: String, res: String) {
    world.inline.pass_through(&name, &base, &req, &res);
}

async fn deploy_inline(world: &mut GatewayWorld, env: &str) {
    let dir = world.gw().await.dir.path().to_path_buf();
    let bundle = world.inline.write(&dir);
    deploy(world, bundle, env).await;
}

#[given(expr = "the inline bundle is deployed to {string}")]
async fn inline_is_deployed(world: &mut GatewayWorld, env: String) {
    deploy_inline(world, &env).await;
    if let Some(Err(reason)) = &world.deployment {
        panic!("the deployment was refused: {reason}");
    }
    world.inline = Default::default();
}

#[when(expr = "I deploy the inline bundle to {string}")]
async fn i_deploy_inline(world: &mut GatewayWorld, env: String) {
    deploy_inline(world, &env).await;
}
