//! Two gateways sharing one Redis (`@needs-redis`). Everything else in
//! the scenario (deployments, the clock, the backend, plain requests)
//! goes through the first gateway as usual.

use crate::{Cluster, GatewayWorld};
use cucumber::{given, when};
use std::time::Duration;

#[given("two gateways that share one Redis")]
async fn two_gateways(world: &mut GatewayWorld) {
    let (first, cluster) = Cluster::start().await;
    world.adopt(first);
    world.cluster = Some(cluster);
}

/// Send to the second gateway, waiting first until it serves what was
/// deployed through the first.
async fn send_second(world: &mut GatewayWorld, verb: &str, path: &str) {
    let (path, headers, body) = (
        world.expand(path),
        world.headers.clone(),
        world.body.clone(),
    );
    let cluster = world.cluster.as_ref().expect("two gateways were started");
    let traffic = cluster.second.traffic;
    cluster.second.progress.settle().await;
    let gw = world.gw().await;
    let mut reply = gw.send_to(traffic, verb, &path, &headers, body.as_deref());
    for _ in 0..100 {
        let got = reply.await;
        if !got.body.contains("ApplicationNotFound") {
            world.statuses.push(got.status);
            world.response = Some(got);
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
        reply = gw.send_to(traffic, verb, &path, &headers, body.as_deref());
    }
    panic!("the second gateway never served {path}");
}

#[when(regex = r"^I send (GET|POST|PUT|DELETE) (\S+) to the second gateway$")]
async fn to_second(world: &mut GatewayWorld, verb: String, path: String) {
    send_second(world, &verb, &path).await;
}

#[when(regex = r"^I send (GET|POST|PUT|DELETE) (\S+) to the second gateway (\d+) times$")]
async fn to_second_repeatedly(world: &mut GatewayWorld, verb: String, path: String, times: usize) {
    for _ in 0..times {
        send_second(world, &verb, &path).await;
    }
}
