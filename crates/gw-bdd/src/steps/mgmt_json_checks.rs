//! Checks on the shape of values in management API replies, where the
//! value itself is not known in advance (times, generated numbers).

use crate::json::at;
use crate::GatewayWorld;
use cucumber::then;
use serde_json::Value;

fn reply(world: &GatewayWorld) -> &Value {
    let (_, body) = world.management.as_ref().expect("a management API call");
    body
}

/// A JSON string holding only digits (an `int64` as Google APIs write it).
#[then(expr = "the management API JSON at {string} is a string of digits")]
fn string_of_digits(world: &mut GatewayWorld, path: String) {
    let body = reply(world);
    let text = at(body, &path).as_str().unwrap_or_default();
    let digits = !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
    assert!(digits, "{path} in {body}");
}

fn number(value: &Value) -> i64 {
    match value {
        Value::String(text) => text.parse().expect("a number in a string"),
        other => other.as_i64().expect("a number"),
    }
}

#[then(expr = "the management API JSON at {string} is {string} plus {int}")]
fn plus(world: &mut GatewayWorld, path: String, base: String, amount: i64) {
    let body = reply(world);
    let (found, from) = (number(at(body, &path)), number(at(body, &base)));
    assert_eq!(found, from + amount, "{body}");
}
