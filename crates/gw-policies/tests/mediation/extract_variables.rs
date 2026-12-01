use crate::medext_support::{config_error, ctx, policy, response_ctx, var};
use gw_core::{MessageContext, Policy, Value, Variables};
use std::sync::Arc;

fn ev(name: &str) -> Arc<dyn Policy> {
    policy(&format!("extract_variables/{name}.xml"))
}

async fn uri_vars(suffix: &str) -> MessageContext {
    let mut ctx = ctx();
    ctx.set("proxy.pathsuffix", suffix);
    ev("uri_path").execute(&mut ctx).await.unwrap();
    ctx
}

#[tokio::test]
async fn uri_path_patterns_match_the_path_suffix() {
    let ctx = uri_vars("/a/b").await;
    assert_eq!(var(&ctx, "urirequest.pathSeg").as_deref(), Some("b"));
    let ctx = uri_vars("/A/b/x").await;
    assert_eq!(var(&ctx, "urirequest.pathSeg").as_deref(), Some("x"));
    let ctx = uri_vars("/a/b/c/d").await;
    assert_eq!(var(&ctx, "urirequest.pathSeg1").as_deref(), Some("b"));
    assert_eq!(var(&ctx, "urirequest.pathSeg2").as_deref(), Some("d"));
    let ctx = uri_vars("/other").await;
    assert_eq!(
        var(&ctx, "urirequest.pathSeg"),
        None,
        "no match, no variable"
    );
}

fn request_with_params() -> MessageContext {
    let mut ctx = ctx();
    let query = [("code", "dbn88271"), ("w", "1"), ("w", "2")];
    ctx.request.query = query.map(|(n, v)| (n.into(), v.into())).to_vec();
    ctx.request.headers.set("Authorization", "Bearer tok-1");
    ctx.request.headers.set(
        "Content-Type",
        "application/x-www-form-urlencoded;charset=UTF-16",
    );
    ctx.request.body = b"greeting=hello+Jane".to_vec();
    ctx.set("braces", "{user} Steve");
    ctx
}

#[tokio::test]
async fn query_header_form_and_variable_patterns_set_prefixed_variables() {
    let mut ctx = request_with_params();
    ev("params").execute(&mut ctx).await.unwrap();
    let get = |name: &str| var(&ctx, &format!("queryinfo.{name}"));
    assert_eq!(get("dbncode").as_deref(), Some("88271"));
    assert_eq!(get("secondW").as_deref(), Some("2"));
    assert_eq!(get("oauthtoken").as_deref(), Some("tok-1"));
    assert_eq!(get("encoding").as_deref(), Some("UTF-16"));
    assert_eq!(get("user").as_deref(), Some("Jane"));
    assert_eq!(get("verb").as_deref(), Some("GET"));
    assert_eq!(get("escaped").as_deref(), Some("Steve"));
}

#[tokio::test]
async fn without_a_prefix_the_name_is_used_and_no_match_sets_nothing() {
    let mut ctx = ctx();
    ctx.request.headers.set("Authorization", "Basic dXNlcg==");
    ev("no_prefix").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "credentials").as_deref(), Some("dXNlcg=="));
    assert_eq!(var(&ctx, "nothing"), None);
}

const GEO: &str = r#"{"count": 2, "ok": true, "results": [
  {"city": "Paris", "geometry": {"location": {"lat": 37.42, "lng": -122.08}}},
  {"city": "Rome"}]}"#;

#[tokio::test]
async fn json_paths_extract_typed_values_from_the_response() {
    let mut ctx = response_ctx(GEO);
    ev("json").execute(&mut ctx).await.unwrap();
    let get = |name: &str| ctx.get(&format!("geocoderesponse.{name}"));
    assert_eq!(get("latitude"), Some(Value::Float(37.42)));
    assert_eq!(get("count"), Some(Value::Int(2)));
    assert_eq!(get("ok"), Some(Value::Bool(true)));
    assert_eq!(get("city"), Some(Value::from("Paris")));
    assert_eq!(
        get("location"),
        Some(Value::from(r#"{"lat":37.42,"lng":-122.08}"#))
    );
    assert_eq!(get("cities"), Some(Value::from(r#"["Paris","Rome"]"#)));
    assert_eq!(get("absent"), None);
}

#[tokio::test]
async fn json_can_be_read_from_a_string_variable() {
    let mut ctx = ctx();
    ctx.set("callout.body", r#"{"id": "u-7"}"#);
    ev("json_from_variable").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "id").as_deref(), Some("u-7"));
}

#[tokio::test]
async fn clear_payload_empties_the_source_after_extraction() {
    let mut ctx = ctx();
    ctx.request.headers.set("Content-Type", "application/json");
    ctx.request.body = br#"{"name": "x"}"#.to_vec();
    ev("clear_payload").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "name").as_deref(), Some("x"));
    assert!(ctx.request.body.is_empty());
}

async fn fault_code(name: &str, ctx: &mut MessageContext) -> String {
    let fault = ev(name).execute(ctx).await.unwrap_err();
    assert_eq!(fault.status, 500);
    fault.code
}

#[tokio::test]
async fn runtime_faults_follow_the_error_reference() {
    let mut empty = response_ctx("");
    assert_eq!(
        fault_code("json", &mut empty).await,
        "steps.extractvariables.ExecutionFailed"
    );
    let mut malformed = response_ctx("{not json");
    assert_eq!(
        fault_code("json", &mut malformed).await,
        "steps.extractvariables.ExecutionFailed"
    );
    let mut request_flow = ctx();
    assert_eq!(
        fault_code("json", &mut request_flow).await,
        "steps.extractvariables.SourceMessageNotAvailable"
    );
    let mut no_variable = ctx();
    assert_eq!(
        fault_code("json_from_variable", &mut no_variable).await,
        "steps.extractvariables.JsonPathParsingFailure"
    );
    let mut cast = ctx();
    cast.request.headers.set("Content-Type", "application/json");
    cast.request.body = br#"{"name": "abc"}"#.to_vec();
    assert_eq!(
        fault_code("json_bad_cast", &mut cast).await,
        "steps.extractvariables.UnableToCast"
    );
    assert_eq!(
        cast.get("extractvariables.EV-cast.failed"),
        Some(Value::Bool(true))
    );
}

#[test]
fn deployment_errors_are_reported_when_the_policy_is_built() {
    let nothing = config_error("extract_variables/nothing.xml");
    assert!(nothing.contains("NothingToExtract"), "{nothing}");
    let bad_path = config_error("extract_variables/bad_json_path.xml");
    assert!(
        bad_path.contains("JSONPathCompilationFailed"),
        "{bad_path}"
    );
}

const ORDER: &str = r#"<order xmlns="urn:orders" id="42"><name>desk</name>
  <item>a</item><item>b</item><total>12.5</total></order>"#;

fn xml_request(content_type: &str) -> MessageContext {
    let mut ctx = ctx();
    ctx.request.headers.set("Content-Type", content_type);
    ctx.request.body = ORDER.as_bytes().to_vec();
    ctx
}

#[tokio::test]
async fn xpaths_extract_typed_values_from_an_xml_payload() {
    let mut ctx = xml_request("application/soap+xml; charset=utf-8");
    ev("xml").execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.get("id"), Some(Value::Int(42)));
    assert_eq!(ctx.get("name"), Some(Value::from("desk")));
    assert_eq!(ctx.get("many"), Some(Value::Bool(true)));
    assert_eq!(ctx.get("present"), Some(Value::Bool(true)), "the default");
    assert_eq!(ctx.get("total"), Some(Value::Float(12.5)));
    let items = var(&ctx, "items").unwrap();
    assert!(items.starts_with("<item") && items.ends_with("b</item>"));
    assert_eq!(ctx.get("absent"), None);
}

#[tokio::test]
async fn xml_is_not_read_without_an_xml_content_type() {
    let mut ctx = xml_request("text/plain");
    ev("xml").execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.get("name"), None);
}
