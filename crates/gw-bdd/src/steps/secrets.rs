//! Where a secret must not appear: the access log and analytics records,
//! the debug sessions' recorded transactions, and the client's response.

use crate::harness::Running;
use crate::GatewayWorld;
use cucumber::{given, then};
use reqwest::Method;

#[given("the gateway writes its access log beside its analytics records")]
async fn with_access_log(world: &mut GatewayWorld) {
    world.adopt(Running::start_with_access_log().await);
}

#[then(expr = "the gateway logged {int} lines")]
async fn logged(world: &mut GatewayWorld, count: usize) {
    let mut lines = Vec::new();
    for _ in 0..100 {
        lines = world.gw().await.log.lines();
        if lines.len() >= count {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(lines.len(), count, "{lines:#?}");
}

/// Checked against every line; on failure the line is not printed, only
/// its number, so a leaked secret does not reach the test output either.
#[then(expr = "nothing the gateway logged contains {string}")]
async fn not_logged(world: &mut GatewayWorld, text: String) {
    let lines = world.gw().await.log.lines();
    let found: Vec<usize> = (0..lines.len())
        .filter(|i| lines[*i].contains(&text))
        .collect();
    assert!(
        found.is_empty(),
        "log lines {found:?} of {} hold it",
        lines.len()
    );
}

#[then(expr = "the response body does not contain {string}")]
fn response_lacks(world: &mut GatewayWorld, text: String) {
    let body = &world.response.as_ref().expect("no response yet").body;
    assert!(!body.contains(&text), "the response body holds it");
}

/// Every transaction the debug session recorded, as the management API
/// gives it.
async fn transactions(world: &mut GatewayWorld, session: &str, proxy: &str) -> Vec<String> {
    let base = format!("/environments/test/apis/{proxy}/revisions/1/debugsessions/{session}/data");
    let gw = world.gw().await;
    let (status, ids) = gw.admin(Method::GET, &base, None).await;
    assert_eq!(status, 200, "{base}");
    let ids = ids.as_array().cloned().unwrap_or_default();
    let mut found = Vec::new();
    for id in ids.iter().filter_map(|id| id.as_str()) {
        let (status, body) = gw.admin(Method::GET, &format!("{base}/{id}"), None).await;
        assert_eq!(status, 200, "{base}/{id}");
        found.push(body.to_string());
    }
    found
}

#[then(
    expr = "the debug session {string} of {string} recorded {int} transactions, none containing {string}"
)]
async fn not_traced(
    world: &mut GatewayWorld,
    session: String,
    proxy: String,
    count: usize,
    text: String,
) {
    let found = transactions(world, &session, &proxy).await;
    assert_eq!(found.len(), count, "transactions recorded");
    let holding = found.iter().filter(|t| t.contains(&text)).count();
    assert_eq!(holding, 0, "transactions holding it");
}
