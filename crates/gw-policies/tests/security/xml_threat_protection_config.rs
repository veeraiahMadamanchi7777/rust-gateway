//! XMLThreatProtection: its <Source> and configuration that cannot be read.

use super::xml_threat_protection::{xml, FIXTURE};
use crate::common::{fixture, policy, try_policy, World};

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
    ctx.response_mut()
        .headers
        .set("Content-Type", "application/xml");
    ctx.response_mut().body = b"<ok/>".to_vec();
    with_source("response").execute(&mut ctx).await.unwrap();
    with_source("message").execute(&mut ctx).await.unwrap();
}
