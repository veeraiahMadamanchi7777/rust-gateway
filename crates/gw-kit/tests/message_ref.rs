use gw_core::{Message, MessageContext};
use gw_kit::MessageRef;

fn ctx() -> MessageContext {
    MessageContext::new(Message::request("GET", "/a"))
}

#[test]
fn message_means_the_request_until_the_response_flow_starts() {
    let mut ctx = ctx();
    ctx.set_response(Message::response(201));
    let message = MessageRef::parse("message");
    assert_eq!(message.get(&ctx).unwrap().verb, "GET");
    ctx.in_response = true;
    assert_eq!(message.get(&ctx).unwrap().status, 201);
}

#[test]
fn the_response_is_not_available_in_the_request_flow() {
    let mut ctx = ctx();
    assert!(MessageRef::parse("response").get(&ctx).is_none());
    ctx.in_response = true;
    assert!(MessageRef::parse("response").get(&ctx).is_some());
}

#[test]
fn a_custom_message_is_found_by_name_and_can_be_created() {
    let mut ctx = ctx();
    let named = MessageRef::parse("calloutResponse");
    assert!(named.get(&ctx).is_none());
    assert!(named.get_mut(&mut ctx).is_none());
    named.put(&mut ctx, Message::response(404));
    named.get_mut(&mut ctx).unwrap().headers.set("X-A", "1");
    assert_eq!(named.get(&ctx).unwrap().headers.get("x-a"), Some("1"));
    assert_eq!(named.name(), "calloutResponse");
}

#[test]
fn writing_through_request_changes_the_request() {
    let mut ctx = ctx();
    MessageRef::Request.get_mut(&mut ctx).unwrap().verb = "POST".into();
    assert_eq!(ctx.request.verb, "POST");
    MessageRef::Response.put(&mut ctx, Message::response(500));
    assert_eq!(ctx.response().status, 500);
}
