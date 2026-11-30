//! The last response from the traffic port. Expected fault names, error
//! codes and statuses come from the Apigee documentation; cite the page
//! in a comment above the scenario.

use crate::json::{at, shown};
use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};

#[then(expr = "the response status is {int}")]
fn response_status(world: &mut GatewayWorld, status: u16) {
    let reply = world.last_response();
    assert_eq!(reply.status, status, "body: {}", reply.body);
}

/// Every response of the scenario so far, such as `200, 200, 429`.
#[then(expr = "the response statuses were {string}")]
fn statuses(world: &mut GatewayWorld, expected: String) {
    let seen: Vec<String> = world.statuses.iter().map(u16::to_string).collect();
    assert_eq!(seen.join(", "), expected);
}

#[then(expr = "the response header {string} is {string}")]
fn header(world: &mut GatewayWorld, name: String, value: String) {
    let expected = world.expand(&value);
    assert_eq!(world.last_response().header(&name), Some(expected.as_str()));
}

#[then(expr = "the response header {string} is present")]
fn header_present(world: &mut GatewayWorld, name: String) {
    let value = world.last_response().header(&name);
    assert!(value.is_some_and(|v| !v.is_empty()), "header {name}");
}

#[then(expr = "the response header {string} is absent")]
fn header_absent(world: &mut GatewayWorld, name: String) {
    assert_eq!(world.last_response().header(&name), None, "header {name}");
}

#[then("the response body is:")]
fn body(world: &mut GatewayWorld, step: &Step) {
    let expected = world.docstring(step);
    assert_eq!(world.last_response().body.trim(), expected.trim());
}

#[then(expr = "the response body is {string}")]
fn body_inline(world: &mut GatewayWorld, expected: String) {
    assert_eq!(world.last_response().body.trim(), world.expand(&expected));
}

#[then(expr = "the response body contains {string}")]
fn body_contains(world: &mut GatewayWorld, text: String) {
    let body = &world.last_response().body;
    assert!(body.contains(&world.expand(&text)), "body: {body}");
}

/// A dotted path such as `fault.detail.errorcode` or `items[0].id`.
/// Strings are compared as written, other values as JSON (`3`, `true`).
#[then(expr = "the response JSON at {string} is {string}")]
fn json_path(world: &mut GatewayWorld, path: String, expected: String) {
    let document = world.last_response().json();
    let found = shown(at(&document, &path));
    assert_eq!(found, world.expand(&expected), "{path} in {document}");
}

fn error_code(world: &GatewayWorld) -> String {
    let document = world.last_response().json();
    shown(at(&document, "fault.detail.errorcode"))
}

/// Apigee's fault name: the last part of `fault.detail.errorcode` in the
/// default fault response (`steps.quota.QuotaViolation` -> `QuotaViolation`).
#[then(expr = "the fault name is {string}")]
fn fault_name(world: &mut GatewayWorld, name: String) {
    let code = error_code(world);
    assert_eq!(code.rsplit('.').next(), Some(name.as_str()), "{code}");
}

/// The whole `fault.detail.errorcode` of the default fault response.
#[then(expr = "the fault code is {string}")]
fn fault_code(world: &mut GatewayWorld, code: String) {
    assert_eq!(error_code(world), code);
}

#[then(expr = "the fault string is {string}")]
fn fault_string(world: &mut GatewayWorld, text: String) {
    let document = world.last_response().json();
    assert_eq!(shown(at(&document, "fault.faultstring")), text);
}

/// Keep a value of the response for later steps, as `${name}`.
#[given(expr = "the response JSON at {string} is kept as {string}")]
#[when(expr = "the response JSON at {string} is kept as {string}")]
#[then(expr = "the response JSON at {string} is kept as {string}")]
fn keep(world: &mut GatewayWorld, path: String, name: String) {
    let document = world.last_response().json();
    world.vars.insert(name, shown(at(&document, &path)));
}
