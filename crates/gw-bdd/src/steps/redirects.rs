//! Redirect responses (302 with a `Location`), as the authorization code
//! and implicit grants answer. The request is sent without following the
//! redirect, and the parameters of the location's query or fragment can
//! be checked and kept.

use crate::reply::Reply;
use crate::GatewayWorld;
use cucumber::{given, then, when};
use reqwest::redirect::Policy;
use reqwest::Method;

#[when(
    regex = r"^I send (GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS) (\S+) without following redirects$"
)]
async fn send_without_redirects(world: &mut GatewayWorld, verb: String, path: String) {
    let path = world.expand(&path);
    let url = format!("http://{}{path}", world.gw().await.instance.traffic);
    let client = reqwest::Client::builder().redirect(Policy::none()).build();
    let method = Method::from_bytes(verb.as_bytes()).expect("an HTTP verb");
    let mut request = client.expect("an HTTP client").request(method, url);
    for (name, value) in &world.headers {
        request = request.header(name, value);
    }
    if let Some(body) = &world.body {
        request = request.body(body.clone());
    }
    let reply = Reply::read(request.send().await.expect("the gateway answers")).await;
    world.statuses.push(reply.status);
    world.response = Some(reply);
}

fn location(world: &GatewayWorld) -> String {
    let reply = world.last_response();
    let location = reply.header("Location");
    location
        .unwrap_or_else(|| panic!("no Location header: {reply:?}"))
        .to_string()
}

/// Percent decoding of one parameter value: `a%20b+c` -> `a b c`.
fn decode(text: &str) -> String {
    let text = text.replace('+', " ");
    let mut out = Vec::new();
    let mut bytes = text.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let hex: Vec<u8> = bytes.by_ref().take(2).collect();
            let hex = String::from_utf8_lossy(&hex).to_string();
            out.push(u8::from_str_radix(&hex, 16).unwrap_or(b'?'));
        } else {
            out.push(byte);
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The value of a parameter in the location's query or fragment.
fn parameter(world: &GatewayWorld, part: &str, name: &str) -> Option<String> {
    let location = location(world);
    let (before, fragment) = location.split_once('#').unwrap_or((&location, ""));
    let query = before.split_once('?').map(|(_, q)| q).unwrap_or("");
    let text = if part == "fragment" { fragment } else { query };
    let pairs = text.split('&').filter_map(|pair| pair.split_once('='));
    let found = pairs.into_iter().find(|(n, _)| *n == name);
    found.map(|(_, value)| decode(value))
}

/// The location without its query and fragment.
#[then(expr = "the response redirects to {string}")]
fn redirects_to(world: &mut GatewayWorld, expected: String) {
    let location = location(world);
    let base = location.split(['?', '#']).next().unwrap_or_default();
    assert_eq!(base, world.expand(&expected), "Location: {location}");
}

#[then(regex = r#"^the redirect has the (query|fragment) parameter "([^"]+)" equal to "([^"]*)"$"#)]
fn redirect_parameter(world: &mut GatewayWorld, part: String, name: String, expected: String) {
    let found = parameter(world, &part, &name);
    let expected = world.expand(&expected);
    assert_eq!(found, Some(expected), "Location: {}", location(world));
}

#[then(regex = r#"^the redirect has no (query|fragment) parameter "([^"]+)"$"#)]
fn no_redirect_parameter(world: &mut GatewayWorld, part: String, name: String) {
    let found = parameter(world, &part, &name);
    assert_eq!(found, None, "Location: {}", location(world));
}

#[given(regex = r#"^the redirect (query|fragment) parameter "([^"]+)" is kept as "([^"]+)"$"#)]
#[then(regex = r#"^the redirect (query|fragment) parameter "([^"]+)" is kept as "([^"]+)"$"#)]
fn keep_redirect_parameter(world: &mut GatewayWorld, part: String, name: String, kept: String) {
    let found = parameter(world, &part, &name);
    let value = found.unwrap_or_else(|| panic!("no {name} in {}", location(world)));
    world.vars.insert(kept, value);
}
