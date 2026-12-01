//! The management listener's `/metrics` page (gateway-only). Counts are
//! updated after the response has gone to the client, so a step that
//! checks a value waits for it, up to two seconds.

use crate::reply::Reply;
use crate::GatewayWorld;
use cucumber::{given, then, when};
use std::time::Duration;

async fn read(world: &mut GatewayWorld) -> Reply {
    let url = format!("http://{}/metrics", world.gw().await.instance.management);
    let response = reqwest::get(url)
        .await
        .expect("the management port answers");
    Reply::read(response).await
}

/// The value of one series, such as `name{label="value"}`.
fn value(page: &str, series: &str) -> Option<f64> {
    let line = page.lines().find(|line| {
        line.strip_prefix(series)
            .is_some_and(|rest| rest.starts_with(' '))
    })?;
    line.rsplit(' ').next()?.parse().ok()
}

#[when("I read the metrics")]
async fn read_metrics(world: &mut GatewayWorld) {
    world.metrics = Some(read(world).await);
}

#[then(expr = "the metrics content type is {string}")]
fn content_type(world: &mut GatewayWorld, expected: String) {
    let page = world.metrics.as_ref().expect("the metrics were read");
    let found = page.headers.iter().find(|(n, _)| n == "content-type");
    assert_eq!(found.map(|(_, v)| v.as_str()), Some(expected.as_str()));
}

#[then(expr = "the metrics mention {string}")]
fn mention(world: &mut GatewayWorld, text: String) {
    let page = world.metrics.as_ref().expect("the metrics were read");
    assert!(page.body.contains(&text), "{}", page.body);
}

#[then(regex = r"^the metric '(.+)' is (at least )?(\d+)$")]
async fn metric(world: &mut GatewayWorld, series: String, at_least: String, expected: f64) {
    let holds = |found: f64| match at_least.is_empty() {
        true => found == expected,
        false => found >= expected,
    };
    let mut page = String::new();
    for _ in 0..100 {
        page = read(world).await.body;
        if value(&page, &series).is_some_and(holds) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!(
        "{series} is {:?}, not {at_least}{expected}:\n{page}",
        value(&page, &series)
    );
}

#[given(regex = r"^I send (GET|POST|PUT|DELETE) (\S+) without waiting for the response$")]
#[when(regex = r"^I send (GET|POST|PUT|DELETE) (\S+) without waiting for the response$")]
async fn send_detached(world: &mut GatewayWorld, verb: String, path: String) {
    let path = world.expand(&path);
    let url = format!("http://{}{path}", world.gw().await.instance.traffic);
    let method = reqwest::Method::from_bytes(verb.as_bytes()).expect("an HTTP verb");
    tokio::spawn(reqwest::Client::new().request(method, url).send());
}

#[given("the shared Redis stops")]
fn redis_stops(world: &mut GatewayWorld) {
    let cluster = world.cluster.as_mut().expect("two gateways were started");
    cluster.stop_redis();
}
