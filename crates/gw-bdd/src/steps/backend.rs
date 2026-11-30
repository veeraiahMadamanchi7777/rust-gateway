//! The scenario's mock backend. Every call the gateway makes to a real
//! host goes to it, so an unchanged bundle needs no edited URL; a target
//! server is pointed at it by name.

use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::given;
use gw_core::Message;
use reqwest::Method;
use serde_json::json;
use std::time::Duration;

/// Change the answer the backend gives from now on.
async fn answer(world: &mut GatewayWorld, change: impl FnOnce(&mut Message)) {
    let mut reply = world.backend_reply.take().unwrap_or(Message::response(200));
    change(&mut reply);
    world.gw().await.backend.set_fallback(reply.clone());
    world.backend_reply = Some(reply);
}

#[given(expr = "the backend responds with status {int}")]
async fn responds_status(world: &mut GatewayWorld, status: u16) {
    answer(world, |reply| reply.status = status).await;
}

#[given(expr = "the backend responds with the header {string} set to {string}")]
async fn header(world: &mut GatewayWorld, name: String, value: String) {
    let value = world.expand(&value);
    answer(world, |reply| reply.headers.set(&name, &value)).await;
}

#[given("the backend responds with the headers:")]
async fn headers(world: &mut GatewayWorld, step: &Step) {
    let pairs = world.pairs(step);
    let set = |reply: &mut Message| pairs.iter().for_each(|(n, v)| reply.headers.set(n, v));
    answer(world, set).await;
}

#[given("the backend responds with the body:")]
async fn body(world: &mut GatewayWorld, step: &Step) {
    let text = world.docstring(step);
    answer(world, |reply| reply.body = text.into_bytes()).await;
}

#[given(expr = "the backend responds with status {int} and the body:")]
async fn status_and_body(world: &mut GatewayWorld, status: u16, step: &Step) {
    let text = world.docstring(step);
    let set = |reply: &mut Message| (reply.status, reply.body) = (status, text.into_bytes());
    answer(world, set).await;
}

#[given("the backend is down")]
async fn down(world: &mut GatewayWorld) {
    world.gw().await.route.take_backend_down();
}

#[given(expr = "the backend takes {int} ms to respond")]
async fn slow(world: &mut GatewayWorld, millis: u64) {
    let delay = Duration::from_millis(millis);
    world.gw().await.backend.set_delay(delay);
}

#[given(expr = "the target server {string} in {string} points at the backend")]
async fn target_server(world: &mut GatewayWorld, name: String, env: String) {
    let gw = world.gw().await;
    gw.ensure_environment(&env).await;
    let port = gw.backend.addr().port();
    let body = json!({"name": name, "host": "127.0.0.1", "port": port, "isEnabled": true});
    let path = format!("/environments/{env}/targetservers");
    let (status, reply) = gw.admin(Method::POST, &path, Some(&body)).await;
    assert!((200..300).contains(&status), "{path}: {status} {reply}");
}
