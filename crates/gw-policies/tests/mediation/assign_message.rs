use crate::medext_support::{config_error, ctx, policy, try_build_with, var};
use gw_core::Value;
use gw_core::Variables;

const DIR: &str = "assign_message";

fn am(name: &str) -> std::sync::Arc<dyn gw_core::Policy> {
    policy(&format!("{DIR}/{name}.xml"))
}

#[tokio::test]
async fn add_appends_headers_and_query_params() {
    let mut ctx = ctx();
    am("add_headers").execute(&mut ctx).await.unwrap();
    assert_eq!(
        ctx.request.headers.get_all("accept"),
        vec!["application/json", "text/xml"]
    );
    assert_eq!(ctx.request.headers.get("X-Key"), Some("abc"));
    assert_eq!(ctx.request.uri(), "/v1/weather/forecast?apikey=abc&lang=en");
}

#[tokio::test]
async fn set_replaces_headers_query_verb_path_and_payload() {
    let mut ctx = ctx();
    ctx.set("target", "users");
    am("set_request").execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.request.headers.get_all("Accept"), vec!["text/plain"]);
    assert_eq!(ctx.request.query_param("apikey"), Some("xyz"));
    assert_eq!(ctx.request.verb, "POST");
    assert_eq!(ctx.request.path, "/v2/users");
    assert_eq!(ctx.request.content(), r#"{"name":"foo", "type":"users"}"#);
    assert_eq!(
        ctx.request.headers.get("Content-Type"),
        Some("application/json")
    );
}

#[tokio::test]
async fn set_changes_the_response_status_and_reason() {
    let mut ctx = ctx();
    ctx.in_response = true;
    ctx.set("code", 201);
    am("set_response").execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.response().status, 201);
    assert_eq!(ctx.response().reason, "Created");
    assert_eq!(ctx.response().content(), "42");
    assert_eq!(
        ctx.response().headers.get("content-type"),
        Some("text/plain")
    );
}

#[tokio::test]
async fn remove_takes_out_named_parts_and_the_payload() {
    let mut ctx = ctx();
    ctx.request.body = b"data".to_vec();
    am("remove_parts").execute(&mut ctx).await.unwrap();
    assert!(ctx.request.query.is_empty());
    assert_eq!(ctx.request.headers.get("User-Agent"), None);
    assert_eq!(
        ctx.request.headers.get("Accept"),
        Some("application/json"),
        "an entry whose text is false is left alone"
    );
    assert!(ctx.request.body.is_empty());
}

#[tokio::test]
async fn actions_run_in_document_order() {
    let mut ctx = ctx();
    am("remove_then_set").execute(&mut ctx).await.unwrap();
    let headers: Vec<_> = ctx.request.headers.iter().collect();
    assert_eq!(headers, vec![("X-Only", "1")]);
    assert!(ctx.request.query.is_empty());
}

#[tokio::test]
async fn assign_variable_takes_a_value_a_reference_a_template_or_a_resource() {
    let xml = crate::medext_support::fixture("assign_message/assign_variables.xml");
    let policy = try_build_with(&xml, &[("jsc/settings.json", r#"{"a":1}"#)]).unwrap();
    let mut ctx = ctx();
    ctx.set("system.lang", "en");
    ctx.set("tpl", "key={request.queryparam.apikey}");
    policy.execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.get("myvar"), Some(Value::from("42")));
    assert_eq!(var(&ctx, "agent").as_deref(), Some("curl/8"));
    assert_eq!(var(&ctx, "fallback").as_deref(), Some("ErrorOnCopy"));
    assert_eq!(var(&ctx, "greeting").as_deref(), Some("en-42-curl/8"));
    assert_eq!(
        var(&ctx, "from.template.variable").as_deref(),
        Some("key=abc")
    );
    assert_eq!(var(&ctx, "settings").as_deref(), Some(r#"{"a":1}"#));
    assert_eq!(ctx.request.headers.get("X-Greeting"), Some("en-42-curl/8"));
}

#[tokio::test]
async fn an_unresolved_variable_raises_the_documented_fault() {
    let mut ctx = ctx();
    let fault = am("unresolved").execute(&mut ctx).await.unwrap_err();
    assert_eq!(fault.name, "UnresolvedVariable");
    assert_eq!(fault.code, "steps.assignmessage.UnresolvedVariable");
    assert_eq!(fault.status, 500);
    assert!(
        fault.message.contains("no.such.variable"),
        "{}",
        fault.message
    );
    assert_eq!(
        ctx.get("assignmessage.AM-unresolved.failed"),
        Some(Value::Bool(true))
    );
}

#[tokio::test]
async fn ignore_unresolved_variables_renders_them_empty() {
    let mut ctx = ctx();
    am("unresolved_ignored").execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.request.headers.get("X-Missing"), Some("ab"));
}

#[tokio::test]
async fn form_params_are_written_as_a_form_body() {
    let mut ctx = ctx();
    am("form_params").execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.request.content(), "username=abc&zip+code=90210");
    assert_eq!(
        ctx.request.headers.get("Content-Type"),
        Some("application/x-www-form-urlencoded")
    );
}

#[tokio::test]
async fn a_payload_may_be_raw_xml_or_use_custom_delimiters() {
    let mut ctx = ctx();
    am("xml_payload").execute(&mut ctx).await.unwrap();
    assert_eq!(
        ctx.request.content(),
        r#"<root><e id="1">abc</e><empty/></root>"#
    );
    am("delimited_payload").execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.request.content(), r#"{"name":"foo", "type":"abc"}"#);
}

#[test]
fn assign_variable_without_a_name_is_rejected_at_deployment() {
    let error = config_error("assign_message/no_variable_name.xml");
    assert!(
        error.contains("AM-bad") && error.contains("<Name>"),
        "{error}"
    );
}
