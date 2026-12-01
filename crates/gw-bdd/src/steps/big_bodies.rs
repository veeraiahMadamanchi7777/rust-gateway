//! Bodies too large to write in a feature file, given by size.

use crate::GatewayWorld;
use cucumber::{given, then, when};
use gw_core::Message;

const MEGABYTE: usize = 1024 * 1024;

#[when(regex = r"^I send (POST|PUT|PATCH|DELETE) (\S+) with a body of (\d+) MB$")]
async fn send_megabytes(world: &mut GatewayWorld, verb: String, path: String, megabytes: usize) {
    let kept = world.body.replace("x".repeat(megabytes * MEGABYTE));
    world.send(&verb, &path).await;
    world.body = kept;
}

#[given(expr = "the backend responds with a body of {int} MB")]
async fn responds_megabytes(world: &mut GatewayWorld, megabytes: usize) {
    let mut reply = world.backend_reply.take().unwrap_or(Message::response(200));
    reply.body = vec![b'y'; megabytes * MEGABYTE];
    world.gw().await.backend.set_fallback(reply.clone());
    world.backend_reply = Some(reply);
}

#[then(expr = "the backend received a request with a body of {int} MB")]
async fn received_megabytes(world: &mut GatewayWorld, megabytes: usize) {
    let last = world.gw().await.backend.last_request();
    let last = last.expect("the backend received no request");
    assert_eq!(last.body.len(), megabytes * MEGABYTE);
}

#[then(expr = "the response body has {int} MB")]
fn response_megabytes(world: &mut GatewayWorld, megabytes: usize) {
    assert_eq!(world.last_response().body.len(), megabytes * MEGABYTE);
}
