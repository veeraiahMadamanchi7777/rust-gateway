//! Checks on a debug session transaction (`DebugSessionTransaction`) read
//! through the management API: its `point` list.

use crate::GatewayWorld;
use cucumber::then;
use serde_json::Value;

fn points(world: &GatewayWorld) -> Vec<Value> {
    let (_, body) = world.management.as_ref().expect("a management API call");
    body["point"].as_array().cloned().unwrap_or_default()
}

/// Some property of a result of the point holds the policy's name.
#[then(expr = "the debug transaction has an {string} point for {string}")]
fn has_point(world: &mut GatewayWorld, id: String, policy: String) {
    let all = points(world);
    let named =
        |p: &&Value| p["id"] == id.as_str() && p.to_string().contains(&format!("\"{policy}\""));
    assert!(all.iter().any(|p| named(&p)), "{all:?}");
}

#[then(expr = "the debug transaction ends with a response of status {string}")]
fn ends_with(world: &mut GatewayWorld, status: String) {
    let all = points(world);
    let last = all.last().expect("a point");
    let result = &last["results"][0];
    assert_eq!(result["ActionResult"], "ResponseMessage", "{last}");
    assert_eq!(result["statusCode"], status.as_str(), "{last}");
}
