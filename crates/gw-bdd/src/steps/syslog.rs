//! A syslog server of the scenario, for MessageLogging. Its port is
//! `${syslog.port}`; the policy names `127.0.0.1` or `localhost` as host.
//! Lines arrive after the response, so the `receives` steps wait for them
//! (up to three seconds).

use crate::syslog::SyslogServer;
use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then};
use std::time::Duration;

async fn start(world: &mut GatewayWorld, protocol: &str, delay: u64) {
    let server = SyslogServer::start(protocol, Duration::from_millis(delay)).await;
    world
        .vars
        .insert("syslog.port".into(), server.port.to_string());
    world.syslog = Some(server);
}

#[given(regex = r"^a syslog server listening on (UDP|TCP|TLS)$")]
async fn listening(world: &mut GatewayWorld, protocol: String) {
    start(world, &protocol, 0).await;
}

/// The server accepts the connection at once and starts reading (or the
/// TLS handshake) only after the wait.
#[given(regex = r"^a syslog server listening on (TCP|TLS) that waits (\d+) ms before reading$")]
async fn listening_slowly(world: &mut GatewayWorld, protocol: String, millis: u64) {
    start(world, &protocol, millis).await;
}

fn server(world: &GatewayWorld) -> &SyslogServer {
    world.syslog.as_ref().expect("no syslog server was started")
}

#[then("the syslog server receives the line:")]
async fn receives_line(world: &mut GatewayWorld, step: &Step) {
    let expected = world.docstring(step);
    let found = server(world).wait_for(|line| line == expected).await;
    let seen = server(world).lines();
    assert!(found.is_some(), "`{expected}` is not among {seen:?}");
}

#[then("the syslog server receives a line matching:")]
async fn receives_matching(world: &mut GatewayWorld, step: &Step) {
    let pattern = world.docstring(step);
    let regex = regex::Regex::new(pattern.trim()).expect("a regular expression");
    let found = server(world).wait_for(|line| regex.is_match(line)).await;
    let seen = server(world).lines();
    assert!(found.is_some(), "nothing matching `{pattern}` in {seen:?}");
}

/// What has arrived so far, without waiting.
#[then(regex = r"^the syslog server has received (\d+) lines?$")]
fn has_received(world: &mut GatewayWorld, expected: usize) {
    let seen = server(world).lines();
    assert_eq!(seen.len(), expected, "lines received: {seen:?}");
}
