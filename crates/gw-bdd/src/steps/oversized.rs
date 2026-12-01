//! Request lines and headers made large on purpose, by size.

use crate::GatewayWorld;
use cucumber::{given, when};

const KILOBYTE: usize = 1024;

#[when(regex = r"^I send GET (\S+) with a query string of (\d+) KB$")]
async fn long_query(world: &mut GatewayWorld, path: String, kilobytes: usize) {
    let query = format!("{path}?q={}", "a".repeat(kilobytes * KILOBYTE));
    world.send("GET", &query).await;
}

/// Spread over headers of 4 KB each, as one header may not be that big.
#[when(regex = r"^I send GET (\S+) with headers of (\d+) KB$")]
async fn large_headers(world: &mut GatewayWorld, path: String, kilobytes: usize) {
    let kept = world.headers.clone();
    for index in 0..kilobytes.div_ceil(4) {
        let value = "h".repeat(4 * KILOBYTE - 20);
        world.headers.push((format!("X-Filler-{index}"), value));
    }
    world.send("GET", &path).await;
    world.headers = kept;
}

#[given(expr = "the backend responds with headers of {int} KB")]
async fn backend_large_headers(world: &mut GatewayWorld, kilobytes: usize) {
    let mut reply = world
        .backend_reply
        .take()
        .unwrap_or(gw_core::Message::response(200));
    for index in 0..kilobytes.div_ceil(4) {
        let value = "h".repeat(4 * KILOBYTE - 20);
        reply.headers.add(&format!("X-Filler-{index}"), &value);
    }
    world.gw().await.backend.set_fallback(reply.clone());
    world.backend_reply = Some(reply);
}
