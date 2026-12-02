//! Helpers for the OAuthV2 tests: token requests and issued tokens.

use crate::common::{fixture_policy, World};
use crate::seed::{KEY, SECRET};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use gw_core::{Fault, Message, MessageContext};
use serde_json::Value;

/// A token request with a form body and the client's Basic credentials.
pub fn token_request(world: &World, form: &str) -> MessageContext {
    let mut request = Message::request("POST", "/oauth/token");
    request
        .headers
        .set("Content-Type", "application/x-www-form-urlencoded");
    let basic = STANDARD.encode(format!("{KEY}:{SECRET}"));
    request
        .headers
        .set("Authorization", &format!("Basic {basic}"));
    request.body = form.as_bytes().to_vec();
    world.ctx(request)
}

pub fn body(message: &Message) -> Value {
    serde_json::from_slice(&message.body).expect("a JSON body")
}

/// Run a token policy and return the JSON it answered with.
pub async fn issue(world: &World, fixture: &str, form: &str) -> Value {
    let mut ctx = token_request(world, form);
    fixture_policy(fixture).execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.response().status, 200);
    body(ctx.response())
}

pub async fn password_grant(world: &World) -> Value {
    let form = "grant_type=password&username=ada&password=pw&scope=read";
    issue(world, "oauth_v2/generate.xml", form).await
}

/// The error body a token policy with `<GenerateResponse>` sends.
pub fn error_body(fault: &Fault) -> Value {
    body(
        fault
            .response
            .as_ref()
            .expect("the fault carries the response"),
    )
}

pub fn field<'a>(json: &'a Value, name: &str) -> &'a str {
    json[name].as_str().unwrap_or_default()
}
