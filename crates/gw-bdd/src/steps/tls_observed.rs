//! What a TLS backend saw over time: handshakes resumed or not, and
//! requests that arrive on their own, such as health checks.

use crate::GatewayWorld;
use cucumber::then;
use std::time::{Duration, Instant};

fn last_resumed(world: &GatewayWorld) -> bool {
    let seen = world.tls.seen();
    seen.last()
        .expect("the TLS backend received no request")
        .resumed
}

#[then("the TLS backend's last handshake resumed a session")]
fn resumed(world: &mut GatewayWorld) {
    assert!(last_resumed(world), "a full handshake was made");
}

#[then("the TLS backend's last handshake was a full handshake")]
fn full(world: &mut GatewayWorld) {
    assert!(!last_resumed(world), "a session was resumed");
}

#[then(expr = "within {int} ms the TLS backend received a request with path {string}")]
async fn within(world: &mut GatewayWorld, millis: u64, path: String) {
    let deadline = Instant::now() + Duration::from_millis(millis);
    let arrived = |world: &GatewayWorld| world.tls.seen().iter().any(|s| s.request.path == path);
    while !arrived(world) {
        assert!(Instant::now() < deadline, "no request for {path} came");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[then(expr = "after {int} ms the TLS backend has received no request")]
async fn none_after(world: &mut GatewayWorld, millis: u64) {
    tokio::time::sleep(Duration::from_millis(millis)).await;
    assert_eq!(world.tls.seen().len(), 0, "the TLS backend was called");
}
