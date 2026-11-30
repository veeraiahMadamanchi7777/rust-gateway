//! XMLThreatProtection at the policy boundary. The fixture is the policy
//! of the reference page's element reference; fault codes and statuses
//! come from its error table, the reasons' wording is this gateway's.

use crate::common::{fixture, fixture_policy, policy, try_policy, var, World};
use gw_core::{Fault, Message, MessageContext, Policy, Value};
use std::sync::Arc;

const FIXTURE: &str = "xml_threat_protection/limits.xml";
const PREFIX: &str = "XMLThreatProtection[XML-Threat-Protection-1]: Execution failed. reason: \
    XMLThreatProtection[XML-Threat-Protection-1]: ";

fn xml(world: &World, body: &[u8]) -> MessageContext {
    let mut request = Message::request("POST", "/");
    request.headers.set("Content-Type", "application/xml");
    request.body = body.to_vec();
    world.ctx(request)
}

async fn screen(policy: &Arc<dyn Policy>, body: &[u8]) -> Result<(), Fault> {
    let world = World::new();
    let mut ctx = xml(&world, body);
    let result = policy.execute(&mut ctx).await;
    let failed = var(&ctx, "xmlattack.XML-Threat-Protection-1.failed");
    assert_eq!(failed == Value::Bool(true), result.is_err());
    result
}

/// The code and the reason of the fault the documented policy raises.
async fn rejected(body: &str) -> (String, String) {
    let fault = screen(&fixture_policy(FIXTURE), body.as_bytes())
        .await
        .expect_err(body);
    assert_eq!(fault.status, 500, "{body}");
    let reason = fault.message.strip_prefix(PREFIX).expect(&fault.message);
    (fault.code.clone(), reason.to_string())
}

#[tokio::test]
async fn a_document_within_every_limit_passes() {
    let body = "<?pi data?>\n<b:book xmlns:b=\"urn:b\" category=\"WEB\" b:n='1'>\
        <!-- short --><title>Learning XML</title><a><b><c><d>5</d></c></b></a></b:book>";
    screen(&fixture_policy(FIXTURE), body.as_bytes())
        .await
        .unwrap();
}

#[tokio::test]
async fn each_limit_is_enforced_and_named_with_its_line() {
    let cases = [
        (
            "<publication_year/>",
            "Exceeded element name length at line 1",
        ),
        (
            "<a>\n<b classification='1'/></a>",
            "Exceeded attribute name length at line 2",
        ),
        (
            "<a xmlns:namespace01='urn:a'/>",
            "Exceeded namespace prefix length at line 1",
        ),
        (
            "<?xml-stylesheet a?><a/>",
            "Exceeded processing instruction target length at line 1",
        ),
        (
            "<a><b><c><d><e>\n\n<f/></e></d></c></b></a>",
            "Exceeded node depth at line 3",
        ),
        (
            "<a b='1' c='2' d='3'/>",
            "Exceeded attribute count per element at line 1",
        ),
        (
            "<a xmlns='urn:a' xmlns:b='urn:b' xmlns:c='urn:c' xmlns:d='urn:d'/>",
            "Exceeded namespace count per element at line 1",
        ),
        ("<a><b/><b/><b/><b/></a>", "Exceeded child count at line 1"),
        (
            "<a>\n<b>0123456789abcdef</b></a>",
            "Exceeded text length at line 2",
        ),
        (
            "<a b='0123456789a'/>",
            "Exceeded attribute value length at line 1",
        ),
        (
            "<a xmlns:b='http://ns1.com'/>",
            "Exceeded namespace URI length at line 1",
        ),
        (
            "<a>\n<!-- This is a comment --></a>",
            "Exceeded comment length at line 2",
        ),
        (
            "<a/>\n<?pi 0123456789a?>",
            "Exceeded processing instruction data length at line 2",
        ),
    ];
    for (body, expected) in cases {
        let (code, reason) = rejected(body).await;
        assert_eq!(code, "steps.xmlthreatprotection.ExecutionFailed", "{body}");
        assert_eq!(reason, expected, "{body}");
    }
}

#[tokio::test]
async fn lengths_are_counted_in_characters_and_namespaces_where_they_are_defined() {
    let passing = [
        // Ten characters, more than ten bytes.
        "<a b='éééééééééé'>ééééééééééééééé</a>",
        // Three definitions on each element; a `>` and an `=` in values.
        "<a xmlns='urn:a' xmlns:b = \"urn:b\" xmlns:c='urn:c' d='x>y=z'>\
            <e xmlns:f='urn:f' xmlns:g='urn:g' xmlns:h='urn:h' i='xmlns:j=1'/></a>",
        // A character reference is one character of the URI.
        "<a xmlns:b='urn:b&#x41;890'/>",
        // The indentation between elements is not a child.
        "<a>\n  <b/>\n  <b/>\n  <b/>\n</a>",
    ];
    for body in passing {
        let result = screen(&fixture_policy(FIXTURE), body.as_bytes()).await;
        assert!(result.is_ok(), "{body}: {result:?}");
    }
}

#[tokio::test]
async fn a_payload_that_is_not_xml_is_invalid_and_a_doctype_is_refused() {
    for body in ["<a><b></a>", "not xml", "<a/><b/>"] {
        let (code, reason) = rejected(body).await;
        assert_eq!(
            code, "steps.xmlthreatprotection.InvalidXMLPayload",
            "{body}"
        );
        assert!(reason.starts_with("Invalid XML payload: "), "{reason}");
    }
    let fault = screen(&fixture_policy(FIXTURE), b"<a>\xff</a>").await;
    assert_eq!(fault.unwrap_err().name, "InvalidXMLPayload");

    let (code, reason) =
        rejected("<?xml version='1.0'?>\n\n<!DOCTYPE a [<!ENTITY b 'c'>]><a/>").await;
    assert_eq!(code, "steps.xmlthreatprotection.ExecutionFailed");
    assert_eq!(reason, "Document type declaration is not allowed at line 3");
}

fn nested(depth: usize) -> String {
    format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth))
}

/// The parser descends once per open element; the policy must not let a
/// payload exhaust the stack, even with no `<NodeDepth>`.
#[tokio::test]
async fn a_very_deep_document_is_refused_instead_of_exhausting_the_stack() {
    let (_, reason) = rejected(&nested(50_000)).await;
    assert_eq!(reason, "Exceeded node depth at line 1");
    let unlimited = policy("<XMLThreatProtection name='XML-Threat-Protection-1'/>");
    screen(&unlimited, nested(1000).as_bytes()).await.unwrap();
    for depth in [1001, 50_000] {
        let body =
            format!("<r>\n</r>\n{}", nested(depth)).replacen("<r>\n</r>\n", "<!-- c\n -->\n", 1);
        let fault = screen(&unlimited, body.as_bytes()).await.unwrap_err();
        assert_eq!(fault.code, "steps.xmlthreatprotection.ExecutionFailed");
        assert!(fault.message.ends_with("Exceeded node depth at line 3"));
    }
    // Tags inside a comment, CDATA or an attribute value are not nesting.
    let tags = "<a>".repeat(2000);
    let flat = format!(
        "<r b='{}'><!-- {tags} --><![CDATA[{tags}]]><c/></r>",
        "&lt;a>".repeat(2000)
    );
    screen(&unlimited, flat.as_bytes()).await.unwrap();
}

#[tokio::test]
async fn only_application_xml_with_a_payload_is_screened() {
    let world = World::new();
    let policy = fixture_policy(FIXTURE);
    for content_type in ["text/xml", "application/json", "application/xmlish"] {
        let mut ctx = xml(&world, b"<publication_year/>");
        ctx.request.headers.set("Content-Type", content_type);
        policy.execute(&mut ctx).await.expect(content_type);
    }
    let mut ctx = xml(&world, b"<publication_year/>");
    ctx.request
        .headers
        .set("Content-Type", " Application/XML ;charset=utf-8");
    policy.execute(&mut ctx).await.unwrap_err();
    policy.execute(&mut xml(&world, b"")).await.unwrap();
}

#[tokio::test]
async fn the_source_must_be_request_response_or_message() {
    let world = World::new();
    let with_source = |source: &str| {
        let config = fixture(FIXTURE);
        policy(&config.replace("<Source>request<", &format!("<Source>{source}<")))
    };
    let mut ctx = xml(&world, b"<publication_year/>");
    ctx.set("just.text", "<a/>");
    ctx.messages.insert("custom".into(), ctx.request.clone());
    let cases = [
        ("message", "ExecutionFailed"),
        ("response", "SourceUnavailable"),
        ("nothing.here", "SourceUnavailable"),
        ("custom", "SourceUnavailable"),
        ("just.text", "NonMessageVariable"),
    ];
    for (source, expected) in cases {
        let fault = with_source(source).execute(&mut ctx).await.unwrap_err();
        assert_eq!(fault.name, expected, "{source}");
        assert_eq!(fault.code, format!("steps.xmlthreatprotection.{expected}"));
        assert_eq!(fault.status, 500);
    }
    ctx.in_response = true;
    ctx.response.headers.set("Content-Type", "application/xml");
    ctx.response.body = b"<ok/>".to_vec();
    with_source("response").execute(&mut ctx).await.unwrap();
    with_source("message").execute(&mut ctx).await.unwrap();
}

#[test]
fn a_limit_or_an_include_attribute_that_cannot_be_read_is_a_config_error() {
    let bad_limit = "<XMLThreatProtection name='X'><ValueLimits><Text>many</Text></ValueLimits>\
        </XMLThreatProtection>";
    let bad_include = "<XMLThreatProtection name='X'><StructureLimits>\
        <ChildCount includeElement='maybe'>3</ChildCount></StructureLimits></XMLThreatProtection>";
    for (config, named) in [(bad_limit, "Text"), (bad_include, "includeElement")] {
        let error = try_policy(config).err().expect(config).to_string();
        assert!(error.contains(named), "{error}");
    }
}
