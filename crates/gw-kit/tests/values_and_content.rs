use gw_core::{Element, Message, MessageContext, Value, Variables};
use gw_kit::{inner_content, set_variable, ValueSource};

fn element(name: &str, text: &str, attrs: &[(&str, &str)]) -> Element {
    Element {
        name: name.into(),
        text: text.into(),
        attrs: attrs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        ..Default::default()
    }
}

#[test]
fn a_value_source_prefers_its_variable_and_falls_back_to_the_literal() {
    let mut ctx = MessageContext::new(Message::request("GET", "/"));
    let both = ValueSource::parse(&element("MapName", "literal", &[("ref", "flow.variable")]));
    assert_eq!(both.resolve(&ctx).as_deref(), Some("literal"));
    ctx.set("flow.variable", "from-variable");
    assert_eq!(both.resolve(&ctx).as_deref(), Some("from-variable"));
    ctx.set("flow.variable", "");
    assert_eq!(
        both.resolve(&ctx).as_deref(),
        Some("literal"),
        "empty counts as unset"
    );

    let attribute = ValueSource::parse(&element("Parameter", "", &[("value", "v")]));
    assert_eq!(attribute.literal(), Some("v"));
    assert!(ValueSource::parse(&element("Parameter", "", &[])).is_empty());
}

#[test]
fn setting_a_message_variable_changes_the_message() {
    let mut ctx = MessageContext::new(Message::request("GET", "/a"));
    ctx.in_response = true;
    set_variable(&mut ctx, "request.header.X-Id", Value::from("7"));
    set_variable(&mut ctx, "request.queryparam.q", Value::from("x"));
    set_variable(&mut ctx, "request.formparam.f", Value::from("a b"));
    set_variable(&mut ctx, "response.status.code", Value::Int(404));
    set_variable(&mut ctx, "message.content", Value::from("body"));
    set_variable(&mut ctx, "custom.header.x", Value::from("plain"));
    assert_eq!(ctx.request.headers.get("x-id"), Some("7"));
    assert_eq!(ctx.request.uri(), "/a?q=x");
    assert_eq!(ctx.request.content(), "f=a+b");
    assert_eq!(ctx.response.status, 404);
    assert_eq!(ctx.response.content(), "body");
    assert_eq!(ctx.get("custom.header.x"), Some(Value::from("plain")));
    assert!(
        ctx.messages.is_empty(),
        "an unknown prefix is a plain variable"
    );
}

#[test]
fn inner_content_is_the_text_or_the_child_elements_as_xml() {
    assert_eq!(
        inner_content(&element("Payload", "{\"a\": 1}", &[])),
        "{\"a\": 1}"
    );
    let mut root = element("root", "", &[]);
    root.children.push(element("e", "a<b", &[("id", "\"1\"")]));
    root.children.push(element("empty", "", &[]));
    let mut payload = element("Payload", "", &[]);
    payload.children.push(root);
    assert_eq!(
        inner_content(&payload),
        "<root><e id=\"&quot;1&quot;\">a&lt;b</e><empty/></root>"
    );
}
