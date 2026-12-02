use crate::medext_support::{config_error, ctx, policy, response_ctx, var};
use gw_core::{MessageContext, Policy};
use std::sync::Arc;

fn x2j(name: &str) -> Arc<dyn Policy> {
    policy(&format!("xml_to_json/{name}.xml"))
}

fn xml_response(body: &str) -> MessageContext {
    let mut ctx = response_ctx(body);
    ctx.response_mut()
        .headers
        .set("Content-Type", "application/xml");
    ctx
}

async fn convert(fixture: &str, xml: &str) -> String {
    let mut ctx = xml_response(xml);
    x2j(fixture).execute(&mut ctx).await.unwrap();
    ctx.response().content()
}

#[tokio::test]
async fn the_response_becomes_json_with_repeats_as_arrays() {
    let mut ctx = xml_response("<a id=\"7\"><b>100</b><c>x</c><c>y</c><d/></a>");
    x2j("default").execute(&mut ctx).await.unwrap();
    assert_eq!(
        ctx.response().content(),
        r#"{"a":{"id":"7","b":"100","c":["x","y"],"d":{}}}"#
    );
    assert_eq!(
        ctx.response().headers.get("Content-Type"),
        Some("application/json")
    );
}

#[tokio::test]
async fn numbers_booleans_and_nulls_are_recognized_on_request() {
    let xml = "<a><b>100</b><c>true</c><d></d><e>value</e><f>1.5</f></a>";
    assert_eq!(
        convert("recognize", xml).await,
        r#"{"a":{"b":100,"c":true,"d":null,"e":"value","f":1.5}}"#
    );
    assert_eq!(
        convert("null_value", "<a><b></b><c>value</c></a>").await,
        r#"{"a":{"b":"not-present","c":"value"}}"#
    );
}

#[tokio::test]
async fn namespaces_are_dropped_unless_the_options_ask_for_them() {
    let xml = r#"<a xmlns="http://ns.com" xmlns:ns1="http://ns1.com"><ns1:b>value</ns1:b></a>"#;
    assert_eq!(convert("default", xml).await, r#"{"a":{"b":"value"}}"#);
    assert_eq!(
        convert("namespaces", xml).await,
        r##"{"a":{"#namespaces":{"&":"http://ns.com","ns1":"http://ns1.com"},"ns1***b":"value"}}"##
    );
}

#[tokio::test]
async fn text_and_attribute_options_shape_the_json() {
    assert_eq!(
        convert("text", "<a>value1<b>value2</b></a>").await,
        r##"{"a":{"#text":"value1","b":{"#text":"value2"}}}"##
    );
    assert_eq!(
        convert("text", "<a>value1\n  <b>value2</b>\n</a>").await,
        r##"{"a":{"#text":"value1\n","b":{"#text":"value2"}}}"##
    );
    assert_eq!(
        convert("attributes", r#"<a attrib1="value1" attrib2="value2"/>"#).await,
        r#"{ "result":{"a":{"FOO_BLOCK":{"BAR_attrib1":"value1","BAR_attrib2":"value2"}}}}"#
    );
}

const SOAP: &str = r#"<soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/">
 <soap:Body><Response xmlns="http://ws.cdyne.com/WeatherWS/"><Result>
   <State>CO</State><City>Denver</City>
 </Result></Response></soap:Body></soap:Envelope>"#;

const TEACHERS: &str = "<teachers><teacher><name>teacherA</name>\
    <studentnames><name>student1</name></studentnames></teacher></teachers>";

#[tokio::test]
async fn strip_levels_and_treat_as_array_reshape_the_tree() {
    assert_eq!(
        convert("strip", SOAP).await,
        r#"{"State":"CO","City":"Denver"}"#
    );
    assert_eq!(
        convert("treat_as_array", TEACHERS).await,
        r#"{"teachers":{"teacher":{"name":"teacherA","studentnames":{"name":["student1"]}}}}"#
    );
    assert_eq!(
        convert("unwrap", TEACHERS).await,
        r#"{"teachers":[{"name":"teacherA","studentnames":["student1"]}]}"#
    );
}

#[tokio::test]
async fn a_format_is_a_named_set_of_options() {
    assert_eq!(
        convert("format_badgerfish", r#"<a x="1">text</a>"#).await,
        r#"{"a":{"@x":"1","$":"text"}}"#
    );
    let both = config_error("xml_to_json/format_and_options.xml");
    assert!(
        both.contains("<Format>") && both.contains("<Options>"),
        "{both}"
    );
    let neither = config_error("xml_to_json/neither.xml");
    assert!(neither.contains("EitherOptionOrFormat"), "{neither}");
    let unknown = config_error("xml_to_json/format_unknown.xml");
    assert!(unknown.contains("UnknownFormat"), "{unknown}");
    let block_only = config_error("xml_to_json/namespace_block_only.xml");
    assert!(block_only.contains("NamespaceBlockName"), "{block_only}");
}

#[tokio::test]
async fn strings_convert_and_bad_input_raises_the_documented_faults() {
    let mut ctx = ctx();
    ctx.set("xml.text", "<a>1</a>");
    x2j("from_string").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "json.text").as_deref(), Some(r#"{"a":"1"}"#));

    let mut malformed = xml_response("<a><b></a>");
    let fault = x2j("default").execute(&mut malformed).await.unwrap_err();
    assert_eq!(fault.code, "steps.xmltojson.ExecutionFailed");
    assert_eq!(fault.status, 500);

    let mut request_flow = crate::medext_support::ctx();
    let fault = x2j("default").execute(&mut request_flow).await.unwrap_err();
    assert_eq!(fault.code, "steps.xmltojson.SourceUnavailable");
}
