//! The JSON body the backend received, one value at a time (a Lambda
//! event, an AWS service call): `"a.b[0]"` paths as in `json.rs`.

use crate::json::{at, shown};
use crate::GatewayWorld;
use cucumber::then;
use serde_json::Value;

/// The expected value is written as `json::shown` writes it: a string
/// without quotes, anything else as JSON (`null`, `false`, `["a","b"]`).
#[then(expr = "the backend received a JSON body with {string} equal to {string}")]
async fn json_value(world: &mut GatewayWorld, path: String, expected: String) {
    let seen = world.gw().await.backend.last_request();
    let body = seen.expect("the backend received no request").content();
    let document: Value = serde_json::from_str(&body).expect("a JSON body");
    let found = shown(at(&document, &path));
    assert_eq!(found, world.expand(&expected), "at `{path}` of {body}");
}
