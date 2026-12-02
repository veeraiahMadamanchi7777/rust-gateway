//! Behaviour of the contracts every policy and the runtime build on.
//! Expected values come from the Apigee documentation.

use async_trait::async_trait;
use gw_core::{
    ConfigError, Element, Fault, Headers, Message, MessageContext, Policy, PolicyDef,
    PolicyRegistry, Value, Variables,
};
use std::sync::Arc;

fn request() -> Message {
    let mut m = Message::request("GET", "/v1/weather/forecast");
    m.query.push(("apikey".into(), "abc".into()));
    m.headers.set("Content-Type", "text/xml");
    m.body = b"hello".to_vec();
    m
}

#[test]
fn headers_are_case_insensitive_and_multi_valued() {
    let mut h = Headers::default();
    h.set("Accept", "application/json");
    h.add("X-Tag", "a");
    h.add("x-tag", "b");
    assert_eq!(h.get("accept"), Some("application/json"));
    assert_eq!(h.get_all("X-TAG"), vec!["a", "b"]);
    h.set("x-tag", "c");
    assert_eq!(h.get_all("X-Tag"), vec!["c"]);
    assert!(h.remove("ACCEPT"));
    assert_eq!(h.get("Accept"), None);
}

#[test]
fn context_exposes_message_parts_as_flow_variables() {
    let mut ctx = MessageContext::new(request());
    ctx.response_mut().status = 503;
    let text = |name: &str| ctx.get(name).map(|v| v.to_string());
    assert_eq!(text("request.verb").as_deref(), Some("GET"));
    assert_eq!(
        text("request.path").as_deref(),
        Some("/v1/weather/forecast")
    );
    assert_eq!(
        text("request.header.content-type").as_deref(),
        Some("text/xml")
    );
    assert_eq!(text("request.queryparam.apikey").as_deref(), Some("abc"));
    assert_eq!(text("request.content").as_deref(), Some("hello"));
    assert_eq!(ctx.get("response.status.code"), Some(Value::Int(503)));
    assert_eq!(ctx.get("request.header.missing"), None);
    assert_eq!(ctx.get("no.such.variable"), None);
}

#[test]
fn custom_variables_can_be_set_and_removed() {
    let mut ctx = MessageContext::new(request());
    ctx.set("proxy.pathsuffix", "/forecast");
    ctx.set("flow.cachehit", true);
    assert_eq!(ctx.get("proxy.pathsuffix"), Some(Value::from("/forecast")));
    assert_eq!(ctx.get("flow.cachehit"), Some(Value::Bool(true)));
    ctx.remove("flow.cachehit");
    assert_eq!(ctx.get("flow.cachehit"), None);
}

#[test]
fn fault_renders_the_default_apigee_error_body() {
    let fault = Fault::new(
        "FailedToResolveAPIKey",
        "steps.oauth.v2.FailedToResolveAPIKey",
        401,
        "Failed to resolve API Key variable request.queryparam.apikey",
    );
    assert_eq!(
        fault.default_body(),
        r#"{"fault":{"faultstring":"Failed to resolve API Key variable request.queryparam.apikey","detail":{"errorcode":"steps.oauth.v2.FailedToResolveAPIKey"}}}"#
    );
}

struct SetVar;

#[async_trait]
impl Policy for SetVar {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        ctx.set("ran", true);
        Ok(())
    }
}

fn definition(kind: &str) -> PolicyDef {
    PolicyDef::from_element(Element {
        name: kind.into(),
        attrs: vec![("name".into(), "P-1".into())],
        ..Default::default()
    })
    .unwrap()
}

#[tokio::test]
async fn registry_builds_a_registered_policy_and_it_runs() {
    let mut registry = PolicyRegistry::default();
    registry.register("SetVar", |_def| Ok(Arc::new(SetVar)));
    let policy = registry.build(&definition("SetVar")).unwrap();
    let mut ctx = MessageContext::new(request());
    policy.execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.get("ran"), Some(Value::Bool(true)));
}

#[test]
fn registry_rejects_an_unknown_policy_kind_by_name() {
    let registry = PolicyRegistry::default();
    let err: ConfigError = registry.build(&definition("XSLTransform")).err().unwrap();
    assert!(err.to_string().contains("XSLTransform"), "{err}");
    assert!(err.to_string().contains("P-1"), "{err}");
}

#[test]
fn policy_definition_reads_the_common_attributes() {
    let el = Element {
        name: "SpikeArrest".into(),
        attrs: vec![
            ("name".into(), "SA-1".into()),
            ("continueOnError".into(), "true".into()),
            ("enabled".into(), "false".into()),
        ],
        ..Default::default()
    };
    let def = PolicyDef::from_element(el).unwrap();
    assert_eq!(
        (
            def.kind.as_str(),
            def.name.as_str(),
            def.enabled,
            def.continue_on_error
        ),
        ("SpikeArrest", "SA-1", false, true)
    );
    assert!(
        PolicyDef::from_element(Element::new("Quota")).is_err(),
        "a policy without a name is invalid"
    );
}
