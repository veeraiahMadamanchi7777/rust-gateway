use crate::medext_support::{ctx, policy, var};
use gw_core::{MessageContext, Policy, Value, Variables};
use std::sync::Arc;

fn j2x(name: &str) -> Arc<dyn Policy> {
    policy(&format!("json_to_xml/{name}.xml"))
}

fn json_request(body: &str) -> MessageContext {
    let mut ctx = ctx();
    ctx.request.headers.set("Content-Type", "application/json");
    ctx.request.body = body.as_bytes().to_vec();
    ctx
}

async fn convert(fixture: &str, body: &str) -> String {
    let mut ctx = json_request(body);
    j2x(fixture).execute(&mut ctx).await.unwrap();
    ctx.request.content()
}

#[tokio::test]
async fn the_request_becomes_xml_with_a_declaration_and_content_type() {
    let mut ctx = json_request(r#"{"a": {"b": 1, "c": "x<y", "d": [true, null]}}"#);
    j2x("default").execute(&mut ctx).await.unwrap();
    assert_eq!(
        ctx.request.content(),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <a><b>1</b><c>x&lt;y</c><d>true</d><d></d></a>"
    );
    assert_eq!(
        ctx.request.headers.get("Content-Type"),
        Some("text/xml;charset=UTF-8")
    );
}

#[tokio::test]
async fn objects_and_arrays_without_a_single_root_get_the_default_names() {
    assert_eq!(
        convert("indent", r#"{"abc": "123", "efg": "234"}"#).await,
        "<Root>\n  <abc>123</abc>\n  <efg>234</efg>\n</Root>\n"
    );
    assert_eq!(
        convert("options", r#"["John Cabot", {"explorer": "Pedro Cabral"}]"#).await,
        "<Array><Item>John Cabot</Item><Item><explorer>Pedro Cabral</explorer></Item></Array>"
    );
    assert_eq!(
        convert("options", r#"{"n": [1, 2, 3]}"#).await,
        "<Array><n>1</n><n>2</n><n>3</n></Array>"
    );
}

#[tokio::test]
async fn attribute_namespace_text_and_null_options_shape_the_xml() {
    let namespaces = r##"{"population": {"#namespaces": {"$default": "http://people",
        "exp": "http://explorers"}, "person": "John Smith", "exp:person": "Pedro Cabral"}}"##;
    assert_eq!(
        convert("options", namespaces).await,
        "<population xmlns=\"http://people\" xmlns:exp=\"http://explorers\">\
         <person>John Smith</person><exp:person>Pedro Cabral</exp:person></population>"
    );
    let attributes = r##"{"person": {"#attrs": {"firstName": "John"}, "@lastName": "Smith",
        "occupation": "explorer", "#text": "25", "First%%%Name": "I_AM_NULL"}}"##;
    assert_eq!(
        convert("options", attributes).await,
        "<person firstName=\"John\" lastName=\"Smith\"><occupation>explorer</occupation>25\
         <First_Name></First_Name></person>"
    );
}

#[tokio::test]
async fn a_message_that_is_not_json_is_left_alone() {
    let mut ctx = json_request(r#"{"a": 1}"#);
    ctx.request.headers.set("Content-Type", "text/plain");
    j2x("default").execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.request.content(), r#"{"a": 1}"#);
}

#[tokio::test]
async fn a_string_variable_converts_into_the_output_variable() {
    let mut ctx = ctx();
    ctx.set("json.text", r#"{"a": "b"}"#);
    j2x("from_string").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "xml.text").as_deref(), Some("<a>b</a>"));
}

#[tokio::test]
async fn the_output_variable_can_be_a_new_message() {
    let mut ctx = json_request(r#"{"a": "b"}"#);
    j2x("to_new_message").execute(&mut ctx).await.unwrap();
    assert!(ctx.messages["converted"].content().ends_with("<a>b</a>"));
    assert_eq!(ctx.request.content(), r#"{"a": "b"}"#);
}

async fn fault_code(fixture: &str, ctx: &mut MessageContext) -> String {
    let fault = j2x(fixture).execute(ctx).await.unwrap_err();
    assert_eq!(fault.status, 500);
    fault.code
}

#[tokio::test]
async fn runtime_faults_follow_the_error_reference() {
    let code = |name: &str| format!("steps.jsontoxml.{name}");
    let mut malformed = json_request("{oops");
    assert_eq!(
        fault_code("default", &mut malformed).await,
        code("ExecutionFailed")
    );
    let mut empty = json_request("");
    assert_eq!(
        fault_code("default", &mut empty).await,
        code("ExecutionFailed")
    );
    let mut missing = ctx();
    assert_eq!(
        fault_code("from_string", &mut missing).await,
        code("SourceUnavailable")
    );
    let mut number = ctx();
    number.set("json.text", 7);
    assert_eq!(
        fault_code("from_string", &mut number).await,
        code("InvalidSourceType")
    );
    let mut no_output = ctx();
    no_output.set("json.text", "{}");
    assert_eq!(
        fault_code("from_string_no_output", &mut no_output).await,
        code("OutputVariableIsNotAvailable")
    );
    let mut mixed = json_request(r#"{"a": 1}"#);
    mixed.set("converted", "a string");
    assert_eq!(
        fault_code("to_new_message", &mut mixed).await,
        code("InCompatibleTypes")
    );
    assert_eq!(
        mixed.get("jsontoxml.J2X-new.failed"),
        Some(Value::Bool(true))
    );
}

#[tokio::test]
async fn a_missing_source_is_named_in_the_fault_message() {
    let fault = j2x("from_string").execute(&mut ctx()).await.unwrap_err();
    assert_eq!(
        fault.message,
        "JSONToXML[J2X-string]: Source json.text is not available"
    );
}
