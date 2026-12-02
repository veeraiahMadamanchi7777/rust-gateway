//! Management API calls whose body is not JSON: `multipart/form-data`
//! uploads (keystore aliases) and plain text, and certificates kept as
//! `${name}` values to put in them. Paths are relative to
//! `/v1/organizations/acme`.

use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use reqwest::multipart::{Form, Part};
use reqwest::RequestBuilder;
use serde_json::Value;

/// Keeps `${<name>.cert}` and `${<name>.key}`.
fn keep_pem(world: &mut GatewayWorld, name: &str, issued: gw_testkit::Issued) {
    world.vars.insert(format!("{name}.cert"), issued.cert_pem);
    world.vars.insert(format!("{name}.key"), issued.key_pem);
}

#[given(expr = "the certificate {string} from the test CA is kept as {string}")]
fn keep_certificate(world: &mut GatewayWorld, common_name: String, name: String) {
    let issued = world.tls.certificate(&common_name, true);
    keep_pem(world, &name, issued);
}

#[given(expr = "an expired certificate from the test CA is kept as {string}")]
fn keep_expired(world: &mut GatewayWorld, name: String) {
    let issued = world.tls.expired();
    keep_pem(world, &name, issued);
}

/// Keeps `${<name>.cert}` only: a CA certificate has no key to give.
#[given(expr = "the test CA certificate is kept as {string}")]
fn keep_ca(world: &mut GatewayWorld, name: String) {
    let pem = world.tls.ca().pem();
    world.vars.insert(format!("{name}.cert"), pem);
}

pub(crate) async fn send(world: &mut GatewayWorld, verb: &str, path: &str, body: Body) {
    let target = world.gw().await.target();
    let method = reqwest::Method::from_bytes(verb.as_bytes()).expect("an HTTP verb");
    let url = format!(
        "{}/v1/organizations/{}{}",
        target.url,
        target.org,
        world.expand(path)
    );
    let request = reqwest::Client::new()
        .request(method, url)
        .bearer_auth(&target.token);
    let reply = body.into(request).send().await.expect("the API answers");
    let status = reply.status().as_u16();
    let text = reply.text().await.expect("a reply body");
    let json = serde_json::from_str(&text).unwrap_or(Value::String(text));
    world.gw().await.instance.progress.settle().await;
    world.management = Some((status, json));
}

pub(crate) enum Body {
    Form(Vec<(String, String)>),
    Text(String),
    /// A `multipart/form-data` body of named binary parts.
    Parts(Vec<(String, Vec<u8>)>),
}

impl Body {
    fn into(self, request: RequestBuilder) -> RequestBuilder {
        match self {
            Body::Text(text) => request.header("content-type", "text/plain").body(text),
            Body::Form(fields) => request.multipart(form(fields)),
            Body::Parts(parts) => {
                request.multipart(parts.into_iter().fold(Form::new(), |form, (name, bytes)| {
                    form.part(name.clone(), Part::bytes(bytes).file_name(name))
                }))
            }
        }
    }
}

/// Every field is sent as a file part named like the field.
fn form(fields: Vec<(String, String)>) -> Form {
    let part = |(name, value): &(String, String)| {
        let part = Part::bytes(value.clone().into_bytes()).file_name(name.clone());
        (name.clone(), part)
    };
    let parts: Vec<_> = fields.iter().map(part).collect();
    parts
        .into_iter()
        .fold(Form::new(), |form, (name, part)| form.part(name, part))
}

/// A table of `| field | value |`; values may hold `${name}` values.
#[when(regex = r"^I call the management API (POST|PUT) (\S+) with the form:$")]
async fn call_with_form(world: &mut GatewayWorld, verb: String, path: String, step: &Step) {
    let fields = world.pairs(step);
    let fields = fields.into_iter().filter(|(name, _)| name != "field");
    send(world, &verb, &path, Body::Form(fields.collect())).await;
}

#[when(regex = r"^I call the management API (POST|PUT) (\S+) with the text:$")]
async fn call_with_text(world: &mut GatewayWorld, verb: String, path: String, step: &Step) {
    let text = world.docstring(step);
    send(world, &verb, &path, Body::Text(text)).await;
}

/// The reply was not JSON, and its text is the value given (both trimmed).
#[then(expr = "the management API reply text is {string}")]
fn reply_text(world: &mut GatewayWorld, expected: String) {
    let (_, body) = world.management.as_ref().expect("a management API call");
    let found = body.as_str().unwrap_or_default().trim();
    assert_eq!(found, world.expand(&expected).trim(), "{body}");
}

#[then(expr = "the management API reply text contains {string}")]
fn reply_text_contains(world: &mut GatewayWorld, expected: String) {
    let (_, body) = world.management.as_ref().expect("a management API call");
    let found = body.as_str().unwrap_or_default();
    assert!(found.contains(&world.expand(&expected)), "{body}");
}

/// `${<first>.cert}` then `${<second>.cert}`, with the line break between
/// the end of one and the start of the next taken out.
#[given(
    expr = "the chain of {string} and {string} without a newline between them is kept as {string}"
)]
fn keep_glued(world: &mut GatewayWorld, first: String, second: String, name: String) {
    let pem = |which: &str| world.vars[&format!("{which}.cert")].trim().to_string();
    let glued = format!("{}{}\n", pem(&first), pem(&second));
    world.vars.insert(name, glued);
}
