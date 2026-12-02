use crate::medext_support::{ctx, fixture, policy, response_ctx, try_build_with, var};
use gw_core::{ConfigError, Policy, Value, Variables};
use std::sync::Arc;

fn js(name: &str) -> Arc<dyn Policy> {
    policy(&format!("javascript/{name}.xml"))
}

/// Build a fixture with the bundle's `jsc` resource files.
fn with_resources(name: &str) -> Result<Arc<dyn Policy>, ConfigError> {
    let file = |name: &str| fixture(&format!("javascript/{name}"));
    let (first, second, main) = (file("first.js"), file("second.js"), file("my-code.js"));
    let resources = [
        ("jsc/lib/first.js", first.as_str()),
        ("jsc/second.js", second.as_str()),
        ("jsc/my-code.js", main.as_str()),
    ];
    try_build_with(&file(&format!("{name}.xml")), &resources)
}

#[tokio::test]
async fn context_reads_sets_and_removes_flow_variables() {
    let mut ctx = ctx();
    ctx.set("count", 21);
    ctx.set("flag", true);
    ctx.set("to.remove", "x");
    js("variables").execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.get("doubled"), Some(Value::Int(42)));
    assert_eq!(ctx.get("ratio"), Some(Value::Float(0.5)));
    assert_eq!(ctx.get("flag"), Some(Value::Bool(true)));
    assert_eq!(ctx.get("USER.name"), Some(Value::from("user-abc")));
    assert_eq!(var(&ctx, "missing.type").as_deref(), Some("object"), "null");
    assert_eq!(var(&ctx, "as.json").as_deref(), Some(r#"{"a":[1,2]}"#));
    assert_eq!(ctx.get("to.remove"), None);
    assert_eq!(ctx.request.headers.get("X-From-Script"), Some("yes"));
    assert_eq!(ctx.get("session.value"), Some(Value::Int(123)));
}

#[tokio::test]
async fn the_request_object_reads_and_changes_the_request() {
    let mut ctx = ctx();
    let cities = [("city", "PaloAlto"), ("city", "NewYork")];
    ctx.request.query = cities.map(|(n, v)| (n.into(), v.into())).to_vec();
    ctx.request.body = br#"{"a": 1}"#.to_vec();
    js("request").execute(&mut ctx).await.unwrap();
    let seen = |name: &str| var(&ctx, &format!("seen.{name}"));
    assert_eq!(seen("accept").as_deref(), Some("application/json"));
    assert_eq!(seen("accept.equal").as_deref(), Some("true"));
    assert_eq!(seen("missing").as_deref(), Some("true"));
    assert_eq!(seen("city").as_deref(), Some("NewYork"));
    assert_eq!(seen("city.count").as_deref(), Some("2"));
    assert_eq!(seen("method").as_deref(), Some("GET"));
    assert_eq!(seen("names").as_deref(), Some("Accept,User-Agent"));
    assert_eq!(seen("json").as_deref(), Some("2"));
    assert_eq!(ctx.request.headers.get("X-New"), Some("added"));
    assert_eq!(ctx.request.headers.get("User-Agent"), None);
    assert_eq!(ctx.request.query_param("lang"), Some("en"));
    assert_eq!(ctx.request.verb, "PUT");
    assert_eq!(ctx.request.content(), r#"{"wrapped":{"a":1}}"#);
}

#[tokio::test]
async fn the_response_object_reads_and_changes_the_response() {
    let mut ctx = response_ctx(r#"{"count": 3}"#);
    ctx.response_mut().reason = "OK".into();
    ctx.set("target.name", "default");
    js("response").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "seen.flow").as_deref(), Some("PROXY_RESP_FLOW"));
    assert_eq!(ctx.get("seen.status"), Some(Value::Int(200)));
    assert_eq!(var(&ctx, "seen.message").as_deref(), Some("OK"));
    assert_eq!(ctx.response().content(), r#"{"count":3,"extra":true}"#);
    assert_eq!(ctx.response().headers.get("X-Count"), Some("3"));
    assert_eq!(ctx.response().status, 202);
    assert_eq!(
        ctx.response().headers.get("X-Apigee-Target"),
        Some("default")
    );
}

#[tokio::test]
async fn includes_run_before_the_resource_and_properties_and_print_work() {
    let mut ctx = ctx();
    with_resources("resources")
        .unwrap()
        .execute(&mut ctx)
        .await
        .unwrap();
    assert_eq!(var(&ctx, "greeting").as_deref(), Some("Hello, Jenny"));
    assert_eq!(var(&ctx, "order").as_deref(), Some("first>second>main"));
    assert_eq!(
        var(&ctx, "javascript.JS-Resources.print").as_deref(),
        Some("Jenny\n8675309 is the number")
    );
    with_resources("source_wins")
        .unwrap()
        .execute(&mut ctx)
        .await
        .unwrap();
    assert_eq!(var(&ctx, "ran").as_deref(), Some("source"));
}

#[tokio::test]
async fn a_script_error_is_script_execution_failed() {
    let mut ctx = ctx();
    let fault = js("throws").execute(&mut ctx).await.unwrap_err();
    assert_eq!(fault.name, "ScriptExecutionFailed");
    assert_eq!(fault.code, "steps.javascript.ScriptExecutionFailed");
    assert_eq!(fault.status, 500);
    assert!(
        fault.message.contains("ReferenceError"),
        "{}",
        fault.message
    );
    assert_eq!(
        ctx.get("javascript.JS-Throws.failed"),
        Some(Value::Bool(true))
    );
    assert_eq!(
        ctx.get("before"),
        Some(Value::Bool(true)),
        "changes made before the error stay"
    );
}

#[tokio::test]
async fn a_script_that_runs_past_the_time_limit_is_stopped() {
    let mut ctx = ctx();
    let started = std::time::Instant::now();
    let fault = js("loops").execute(&mut ctx).await.unwrap_err();
    assert!(started.elapsed().as_millis() < 2000);
    assert_eq!(fault.code, "steps.javascript.ScriptExecutionFailed");
    assert!(
        fault
            .message
            .contains("Javascript runtime exceeded limit of 50ms"),
        "{}",
        fault.message
    );
}

#[tokio::test]
async fn http_client_is_not_available() {
    let fault = js("http_client").execute(&mut ctx()).await.unwrap_err();
    assert!(fault.message.contains("httpClient"), "{}", fault.message);
}

#[test]
fn deployment_errors_name_the_documented_problem() {
    for (file, error) in [
        ("no_source", "NoResourceURLOrSource"),
        ("wrong_type", "WrongResourceType"),
        ("missing_file", "InvalidResourceUrlReference"),
        ("bad_format", "InvalidResourceUrlFormat"),
    ] {
        let message = with_resources(file).err().map(|e| e.to_string());
        let message = message.unwrap_or_else(|| panic!("{file} should be rejected"));
        assert!(message.contains(error), "{file}: {message}");
    }
}
