//! The shape of values in a JSON response (a string or a number, as
//! `RFCCompliantRequestResponse` changes it), and the parts of a JWT
//! access token kept from a response.

use crate::json::{at, shown};
use crate::GatewayWorld;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use cucumber::then;
use serde_json::Value;

#[then(regex = r#"^the response JSON at "([^"]+)" is a (string|number|array)$"#)]
fn json_kind(world: &mut GatewayWorld, path: String, kind: String) {
    let document = world.last_response().json();
    let value = at(&document, &path);
    let fits = match kind.as_str() {
        "string" => value.is_string(),
        "number" => value.is_number(),
        _ => value.is_array(),
    };
    assert!(fits, "{path} is not a {kind}: {value}");
}

/// The header or the claims of the JWT held in `${name}`.
fn jwt_part(world: &GatewayWorld, name: &str, part: &str) -> Value {
    let token = world.vars.get(name).unwrap_or_else(|| panic!("no ${name}"));
    let index = if part == "header" { 0 } else { 1 };
    let encoded = token.split('.').nth(index).expect("a JWT has three parts");
    let bytes = URL_SAFE_NO_PAD.decode(encoded).expect("base64url");
    serde_json::from_slice(&bytes).expect("a JSON object")
}

#[then(
    regex = r#"^the access token JWT "([^"]+)" has the (header|claim) "([^"]+)" equal to "([^"]*)"$"#
)]
fn jwt_value(world: &mut GatewayWorld, name: String, part: String, field: String, value: String) {
    let found = jwt_part(world, &name, &part);
    assert_eq!(shown(&found[&field]), world.expand(&value), "{found}");
}

#[then(regex = r#"^the access token JWT "([^"]+)" has the (header|claim) "([^"]+)"$"#)]
fn jwt_has(world: &mut GatewayWorld, name: String, part: String, field: String) {
    let found = jwt_part(world, &name, &part);
    assert!(!found[&field].is_null(), "no {field} in {found}");
}
