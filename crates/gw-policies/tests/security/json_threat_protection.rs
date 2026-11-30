use crate::common::{fixture, fixture_policy, policy, run, var, World};
use gw_core::{Message, MessageContext, Value};

fn json(world: &World, body: &str) -> MessageContext {
    let mut request = Message::request("POST", "/");
    request.headers.set("Content-Type", "application/json");
    request.body = body.as_bytes().to_vec();
    world.ctx(request)
}

async fn reason(body: &str) -> Option<String> {
    let world = World::new();
    let mut ctx = json(&world, body);
    let result = fixture_policy("json_threat_protection/limits.xml")
        .execute(&mut ctx)
        .await;
    let fault = result.err()?;
    let expected = (
        "ExecutionFailed",
        "steps.jsonthreatprotection.ExecutionFailed",
        500,
    );
    assert_eq!(
        (fault.name.as_str(), fault.code.as_str(), fault.status),
        expected
    );
    assert_eq!(var(&ctx, "jsonattack.JTP-1.failed"), Value::Bool(true));
    Some(fault.message)
}

#[tokio::test]
async fn a_payload_within_the_limits_passes() {
    assert_eq!(reason(r#"{"name": "ok", "tags": [1, 2, 3]}"#).await, None);
}

#[tokio::test]
async fn each_limit_is_enforced() {
    let cases = [
        (r#"[1, 2, 3, 4]"#, "Exceeded array element count"),
        (r#"{"a": {"b": {"c": {}}}}"#, "Exceeded container depth"),
        (r#"{"a": 1, "b": 2, "c": 3}"#, "Exceeded object entry count"),
        (r#"{"toolong": 1}"#, "Exceeded object entry name length"),
        (r#"{"a": "12345678901"}"#, "Exceeded string value length"),
        (r#"{"a": "#, "Execution failed"),
    ];
    for (body, expected) in cases {
        let message = reason(body)
            .await
            .unwrap_or_else(|| panic!("{body} must be rejected"));
        assert!(message.contains(expected), "{body}: {message}");
        assert!(message.starts_with("JSONThreatProtection[JTP-1]: Execution failed. reason: "));
    }
}

#[tokio::test]
async fn a_payload_that_is_not_json_content_is_not_checked() {
    let world = World::new();
    let mut ctx = json(&world, "[1, 2, 3, 4]");
    ctx.request.headers.set("Content-Type", "text/plain");
    run(
        &fixture_policy("json_threat_protection/limits.xml"),
        &mut ctx,
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn the_source_must_be_an_available_message() {
    let world = World::new();
    let with_source = |source: &str| {
        let config = fixture("json_threat_protection/limits.xml");
        policy(&config.replace("<Source>request<", &format!("<Source>{source}<")))
    };
    let f = with_source("response")
        .execute(&mut world.get())
        .await
        .unwrap_err();
    assert_eq!(f.code, "steps.jsonthreatprotection.SourceUnavailable");
    assert_eq!(f.status, 500);
    let f = with_source("calloutResponse")
        .execute(&mut world.get())
        .await
        .unwrap_err();
    assert_eq!(f.name, "SourceUnavailable");

    let mut ctx = world.get();
    ctx.set("just.text", "{}");
    let f = with_source("just.text")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    assert_eq!(f.code, "steps.jsonthreatprotection.NonMessageVariable");
}
