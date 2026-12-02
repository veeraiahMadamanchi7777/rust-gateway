//! CredentialSource, CacheKeyBuilder, variable assignment and message
//! sources: the pieces that read from or write to a request.

use gw_core::{Element, Message, MessageContext, Value, Variables};
use gw_kit::{
    form_param, set_variable, CacheKeyBuilder, CredentialSource, ElementReader, MessageRef,
};

/// A threat protection policy's `<Source>`.
fn source<'a>(ctx: &'a MessageContext, name: &str) -> Option<&'a Message> {
    MessageRef::parse(name).get(ctx)
}

fn ctx() -> MessageContext {
    let mut request = Message::request("POST", "/token");
    request.headers.set("Authorization", "Bearer abc.def");
    request.query.push(("apikey".into(), "k-1".into()));
    request.body = b"grant_type=password&user+name=a%40b.c".to_vec();
    MessageContext::new(request)
}

#[test]
fn credentials_are_read_from_variables_headers_and_form_bodies() {
    let ctx = ctx();
    let read = |source: CredentialSource| source.read(&ctx);
    assert_eq!(read(CredentialSource::bearer()).as_deref(), Some("abc.def"));
    let key = CredentialSource::variable("request.queryparam.apikey");
    assert_eq!(read(key).as_deref(), Some("k-1"));
    let form = CredentialSource::variable("request.formparam.grant_type");
    assert_eq!(read(form).as_deref(), Some("password"));
    assert_eq!(read(CredentialSource::variable("missing")), None);
    let basic = CredentialSource::Scheme {
        header: "Authorization".into(),
        scheme: "Basic".into(),
    };
    assert_eq!(read(basic), None, "the scheme must match");
    assert_eq!(
        form_param(&ctx.request, "user name").as_deref(),
        Some("a@b.c")
    );
}

fn element(name: &str, text: &str, children: Vec<Element>) -> Element {
    Element {
        name: name.into(),
        text: text.into(),
        children,
        ..Default::default()
    }
}

#[test]
fn cache_keys_join_prefix_or_scope_with_the_fragments() {
    let mut by_ref = Element::new("KeyFragment");
    by_ref
        .attrs
        .push(("ref".into(), "request.queryparam.apikey".into()));
    let fragments = vec![element("KeyFragment", "token", vec![]), by_ref];
    let mut key = fragments.clone();
    key.insert(0, element("Prefix", "UserToken", vec![]));
    let prefixed = element("LookupCache", "", vec![element("CacheKey", "", key)]);
    let scoped = element(
        "LookupCache",
        "",
        vec![
            element("CacheKey", "", fragments),
            element("Scope", "Application", vec![]),
        ],
    );
    let mut ctx = ctx();
    ctx.set("apiproxy.name", "weather");
    let build = |config: &Element| {
        let reader = ElementReader::new("LC-1", config);
        CacheKeyBuilder::read(&reader)
            .unwrap()
            .build("acme", "test", &ctx)
    };
    assert_eq!(build(&prefixed), "acme__test__UserToken__token__k-1");
    assert_eq!(build(&scoped), "acme__test__weather__token__k-1");
    let bad = element("LookupCache", "", vec![element("Scope", "Global", vec![])]);
    assert!(
        CacheKeyBuilder::read(&ElementReader::new("LC-1", &bad)).is_err(),
        "no CacheKey"
    );
}

#[test]
fn assigning_a_message_variable_changes_the_message() {
    let mut ctx = ctx();
    let set = |ctx: &mut MessageContext, name: &str, value: &str| {
        set_variable(ctx, name, Value::from(value))
    };
    set(&mut ctx, "request.header.X-Trace", "t-1");
    set(&mut ctx, "request.queryparam.apikey", "k-2");
    set(&mut ctx, "response.status.code", "202");
    set(&mut ctx, "custom.value", "v");
    assert_eq!(ctx.request.headers.get("x-trace"), Some("t-1"));
    assert_eq!(ctx.request.query_param("apikey"), Some("k-2"));
    // Apigee: reference/variables-reference, response.status.code has the
    // scope "Target response": before the response exists the name is a
    // plain variable and no response is made up.
    assert_eq!(ctx.response().status, 0);
    assert_eq!(ctx.get("response.status.code"), Some(Value::from("202")));
    assert_eq!(ctx.get("custom.value"), Some(Value::from("v")));
}

#[test]
fn a_source_names_the_message_for_the_current_flow() {
    let mut ctx = ctx();
    assert_eq!(
        source(&ctx, "message").map(|m| m.verb.as_str()),
        Some("POST")
    );
    assert!(
        source(&ctx, "response").is_none(),
        "no response in the request flow"
    );
    assert!(source(&ctx, "calloutResponse").is_none());
    ctx.in_response = true;
    ctx.response_mut().status = 200;
    assert_eq!(source(&ctx, "message").map(|m| m.status), Some(200));
    ctx.messages
        .insert("calloutResponse".into(), Message::response(404));
    assert_eq!(source(&ctx, "calloutResponse").map(|m| m.status), Some(404));
}
