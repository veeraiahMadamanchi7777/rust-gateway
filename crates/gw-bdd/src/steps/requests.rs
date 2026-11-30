//! Requests to the traffic port, over real HTTP. Headers and a body
//! given beforehand stay for every request that follows in the scenario.

use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, when};

const VERBS: &str = "GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS";

#[given(expr = "the request header {string} is {string}")]
fn request_header(world: &mut GatewayWorld, name: String, value: String) {
    let value = world.expand(&value);
    world
        .headers
        .retain(|(n, _)| !n.eq_ignore_ascii_case(&name));
    world.headers.push((name, value));
}

#[given("the request body is:")]
fn request_body(world: &mut GatewayWorld, step: &Step) {
    world.body = Some(world.docstring(step));
}

#[when(regex = r"^I send (GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS) (\S+)$")]
async fn send(world: &mut GatewayWorld, verb: String, path: String) {
    debug_assert!(VERBS.contains(&verb));
    world.send(&verb, &path).await;
}

#[when(regex = r"^I send (GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS) (\S+) with (?:the )?headers:$")]
async fn send_with_headers(world: &mut GatewayWorld, verb: String, path: String, step: &Step) {
    let extra = world.pairs(step);
    let kept = std::mem::take(&mut world.headers);
    world.headers = kept.iter().cloned().chain(extra).collect();
    world.send(&verb, &path).await;
    world.headers = kept;
}

#[when(regex = r"^I send (GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS) (\S+) with (?:the )?body:$")]
async fn send_with_body(world: &mut GatewayWorld, verb: String, path: String, step: &Step) {
    let kept = world.body.replace(world.docstring(step));
    world.send(&verb, &path).await;
    world.body = kept;
}

#[when(regex = r"^I send (GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS) (\S+) (\d+) times$")]
async fn send_repeatedly(world: &mut GatewayWorld, verb: String, path: String, times: usize) {
    for _ in 0..times {
        world.send(&verb, &path).await;
    }
}
