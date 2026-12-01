use crate::medext_support::fakes::Fakes;
use crate::medext_support::{policy, var};
use gw_core::{Message, Policy};
use std::sync::Arc;
use std::time::Duration;

fn sc(name: &str) -> Arc<dyn Policy> {
    policy(&format!("service_callout/{name}.xml"))
}

fn reply(fakes: &Fakes, status: u16, body: &str) {
    let mut message = Message::response(status);
    message.headers.set("Content-Type", "application/json");
    message.body = body.as_bytes().to_vec();
    *fakes.http.reply.lock().unwrap() = Ok(message);
}

#[tokio::test]
async fn an_inline_request_is_sent_and_the_response_is_stored() {
    let fakes = Fakes::default();
    reply(&fakes, 200, r#"{"id": 7}"#);
    let mut ctx = fakes.ctx();
    ctx.set("resource", "users");
    sc("inline").execute(&mut ctx).await.unwrap();
    let sent = fakes.http.sent.lock().unwrap();
    assert_eq!(sent[0].url, "http://example.com/users?w=abc");
    assert_eq!(sent[0].timeout, Duration::from_millis(30000));
    assert_eq!(sent[0].message.verb, "POST");
    assert_eq!(
        sent[0].message.headers.get("Accept"),
        Some("application/json")
    );
    assert_eq!(
        sent[0].message.content(),
        r#"{"message":"my test message"}"#
    );
    assert_eq!(
        var(&ctx, "calloutResponse.content").as_deref(),
        Some(r#"{"id": 7}"#)
    );
    assert_eq!(
        var(&ctx, "calloutResponse.header.Content-Type").as_deref(),
        Some("application/json")
    );
    assert_eq!(
        var(&ctx, "servicecallout.SC-GetUserData.target.url").as_deref(),
        Some("http://example.com/users?w=abc")
    );
    assert_eq!(ctx.request.verb, "GET", "the proxy request is untouched");
}

#[tokio::test]
async fn a_request_message_made_earlier_is_sent_from_its_variable() {
    let fakes = Fakes::default();
    let mut ctx = fakes.ctx();
    let mut prepared = Message::request("PUT", "/items/9");
    prepared.query.push(("full".into(), "true".into()));
    prepared.body = b"data".to_vec();
    ctx.messages.insert("myRequest".into(), prepared);
    sc("variable").execute(&mut ctx).await.unwrap();
    let sent = fakes.http.sent.lock().unwrap();
    assert_eq!(sent[0].url, "http://example.com/base/items/9?full=true");
    assert_eq!(sent[0].message.verb, "PUT");
    assert_eq!(
        ctx.messages["myRequest"].content(),
        "data",
        "clearPayload=false keeps the request"
    );
}

#[tokio::test]
async fn defaults_are_a_get_with_a_55_second_timeout_and_a_cleared_request() {
    let fakes = Fakes::default();
    reply(&fakes, 404, "nothing");
    let mut ctx = fakes.ctx();
    sc("defaults").execute(&mut ctx).await.unwrap();
    // No <Response>: the call is sent without the flow waiting for it.
    while fakes.http.sent.lock().unwrap().is_empty() {
        tokio::task::yield_now().await;
    }
    let sent = fakes.http.sent.lock().unwrap();
    assert_eq!(sent[0].message.verb, "GET");
    assert_eq!(sent[0].url, "http://example.com/log");
    assert_eq!(sent[0].timeout, Duration::from_millis(55000));
    assert!(
        !ctx.messages.contains_key("servicecallout.request"),
        "clearPayload defaults to true"
    );
}
