use crate::medext_support::{ctx, policy};
use gw_core::{Message, Policy};
use std::sync::Arc;

fn am(name: &str) -> Arc<dyn Policy> {
    policy(&format!("assign_message/{name}.xml"))
}

#[tokio::test]
async fn copy_fills_a_new_named_request_from_the_request() {
    let mut ctx = ctx();
    am("copy_to_new").execute(&mut ctx).await.unwrap();
    let made = &ctx.messages["MyCustomRequest"];
    assert_eq!(made.headers.get("Accept"), Some("application/json"));
    assert_eq!(made.headers.get("User-Agent"), None, "not selected");
    assert_eq!(made.query_param("apikey"), Some("abc"));
    assert_eq!(made.verb, "GET");
    assert_eq!(made.path, "/v1/weather/forecast");
}

#[tokio::test]
async fn an_empty_copy_copies_everything() {
    let mut ctx = ctx();
    ctx.in_response = true;
    ctx.set_response(Message::response(200));
    ctx.response_mut().headers.set("X-Old", "1");
    let mut second = Message::response(404);
    second.headers.set("X-New", "2");
    second.body = b"gone".to_vec();
    ctx.messages.insert("secondResponse".into(), second.clone());
    am("copy_all").execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.response(), &second);
}

#[tokio::test]
async fn copying_from_a_non_message_variable_is_a_fault() {
    let mut ctx = ctx();
    ctx.set("some.text", "just a string");
    let fault = am("copy_non_message").execute(&mut ctx).await.unwrap_err();
    assert_eq!(fault.code, "steps.assignmessage.VariableOfNonMsgType");
    assert_eq!(fault.status, 500);
}

#[tokio::test]
async fn assign_to_an_unknown_message_without_create_new_is_a_fault() {
    let mut ctx = ctx();
    let fault = am("assign_to_missing").execute(&mut ctx).await.unwrap_err();
    assert_eq!(fault.name, "UnresolvedVariable");
    assert!(fault.message.contains("notThere"), "{}", fault.message);
}

#[tokio::test]
async fn create_new_makes_a_response_with_status_200() {
    let mut ctx = ctx();
    am("new_response").execute(&mut ctx).await.unwrap();
    let made = &ctx.messages["partner.response"];
    assert_eq!(made.status, 200);
    assert_eq!(made.content(), "hi");
    assert_eq!(ctx.request.content(), "", "the request is untouched");
}
