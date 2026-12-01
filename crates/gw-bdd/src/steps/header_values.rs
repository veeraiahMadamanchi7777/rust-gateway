//! Headers that hold several values: every value, in order, where the
//! other header steps look at the first one only.

use crate::GatewayWorld;
use cucumber::then;

fn listed(expected: &str) -> Vec<String> {
    let values = expected.split(',').map(|v| v.trim().to_string());
    values.filter(|v| !v.is_empty()).collect()
}

/// The values are written comma separated: `"a, b"`.
#[then(expr = "the response header {string} has the values {string}")]
fn response_values(world: &mut GatewayWorld, name: String, expected: String) {
    let reply = world.last_response();
    let named = reply
        .headers
        .iter()
        .filter(|(n, _)| n.eq_ignore_ascii_case(&name));
    let values: Vec<String> = named.map(|(_, value)| value.clone()).collect();
    assert_eq!(values, listed(&world.expand(&expected)), "header {name}");
}

#[then(expr = "the backend received a request with header {string} having the values {string}")]
async fn received_values(world: &mut GatewayWorld, name: String, expected: String) {
    let seen = world.gw().await.backend.last_request();
    let request = seen.expect("the backend received no request");
    let expected = listed(&world.expand(&expected));
    assert_eq!(request.headers.get_all(&name), expected, "header {name}");
}
