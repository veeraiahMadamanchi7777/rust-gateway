//! Shutting the scenario's gateway down, alone or while a request is in
//! flight, and what a client sees of it.

use crate::reply::Reply;
use crate::GatewayWorld;
use cucumber::{then, when};
use std::time::{Duration, Instant};

async fn shut_down(world: &mut GatewayWorld, grace: u64) {
    let started = Instant::now();
    let gw = world.gw().await;
    gw.instance.shutdown(Duration::from_millis(grace)).await;
    world.shutdown_took = Some(started.elapsed());
}

#[when(expr = "the gateway shuts down with a grace period of {int} ms")]
async fn shuts_down(world: &mut GatewayWorld, grace: u64) {
    shut_down(world, grace).await;
}

/// The request is sent first; shutdown begins 100 ms later.
#[when(
    regex = r"^I send GET (\S+) and the gateway shuts down with a grace period of (\d+) ms while it is in flight$"
)]
async fn shuts_down_in_flight(world: &mut GatewayWorld, path: String, grace: u64) {
    let url = format!("http://{}{path}", world.gw().await.instance.traffic);
    let request = tokio::spawn(async move {
        let response = reqwest::get(url).await.ok()?;
        response.error_for_status_ref().ok().map(|_| ())?;
        Some(Reply::read(response).await)
    });
    tokio::time::sleep(Duration::from_millis(100)).await;
    shut_down(world, grace).await;
    world.response = request.await.expect("the request task ends");
    world.in_flight_cut_off = world.response.is_none();
    world
        .statuses
        .extend(world.response.iter().map(|r| r.status));
}

#[then("the request in flight was cut off")]
fn cut_off(world: &mut GatewayWorld) {
    assert!(world.in_flight_cut_off, "it got {:?}", world.response);
}

#[then(expr = "the shutdown took less than {int} ms")]
fn took_less_than(world: &mut GatewayWorld, millis: u64) {
    let took = world.shutdown_took.expect("the gateway was not shut down");
    assert!(took < Duration::from_millis(millis), "it took {took:?}");
}

#[then("the gateway accepts no new connections")]
async fn accepts_nothing(world: &mut GatewayWorld) {
    let addr = world.gw().await.instance.traffic;
    let attempt = tokio::net::TcpStream::connect(addr).await;
    assert!(attempt.is_err(), "a connection to {addr} was accepted");
}
