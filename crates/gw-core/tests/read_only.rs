//! Read-only variables keep their values once the runtime has sealed the
//! context; `RequestInfo` backs the built-in names.

use gw_core::{FlowStage, Message, MessageContext, Value, Variables, SKIP_TO_RESPONSE};

fn sealed() -> MessageContext {
    let mut ctx = MessageContext::new(Message::default());
    ctx.set("apiproxy.name", "orders");
    ctx.set("client.ip", "10.0.0.1");
    ctx.seal();
    ctx
}

#[test]
fn a_sealed_context_keeps_read_only_variables() {
    let mut ctx = sealed();
    ctx.set("apiproxy.name", "other");
    ctx.remove("client.ip");
    ctx.set("custom", "yes");
    assert_eq!(ctx.get("apiproxy.name"), Some("orders".into()));
    assert_eq!(ctx.info().proxy, "orders");
    assert_eq!(ctx.get("client.ip"), Some("10.0.0.1".into()));
    assert_eq!(ctx.get("custom"), Some("yes".into()));
}

#[test]
fn the_runtime_still_changes_them() {
    let mut ctx = sealed();
    ctx.set_built_in("target.name", "default");
    ctx.enter_stage(FlowStage::TargetRequest);
    assert_eq!(ctx.get("target.name"), Some("default".into()));
    assert_eq!(
        ctx.get("gateway.flow.stage"),
        Some("TARGET_REQ_FLOW".into())
    );
}

#[test]
fn respond_now_shows_as_the_skip_variable() {
    let mut ctx = sealed();
    assert_eq!(ctx.get(SKIP_TO_RESPONSE), None);
    ctx.respond_now();
    assert!(ctx.responding_now());
    assert_eq!(ctx.get(SKIP_TO_RESPONSE), Some(Value::Bool(true)));
}
