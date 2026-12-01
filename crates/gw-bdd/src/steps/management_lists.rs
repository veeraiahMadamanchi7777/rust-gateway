//! Checks on lists in management API replies.

use crate::json::at;
use crate::GatewayWorld;
use cucumber::then;

#[then(expr = "the management API JSON at {string} has {int} items")]
fn item_count(world: &mut GatewayWorld, path: String, expected: usize) {
    let (_, body) = world
        .management
        .as_ref()
        .expect("a management API call was made");
    let found = at(body, &path).as_array().map_or(0, Vec::len);
    assert_eq!(found, expected, "{body}");
}
