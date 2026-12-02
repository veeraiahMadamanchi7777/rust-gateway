//! The policy's faults and fault variables (Apigee's page, "Runtime
//! errors" and "Fault variables") and its deployment errors.

use super::{json_request, oas};
use crate::common::{text, var, World};
use gw_core::{Message, Value};

const SPEC: &str = r#"{"openapi": "3.0.1", "info": {"title": "P", "version": "1"},
  "paths": {"/persons/{id}": {"get": {"responses": {"200": {"description": "ok"}}}}}}"#;

fn policy(source: &str) -> String {
    format!(
        r#"<OASValidation name="OAS-1">
  <OASResource>oas://my-spec1.json</OASResource>
  <Source>{source}</Source>
</OASValidation>"#
    )
}

#[tokio::test]
async fn a_rejected_request_sets_the_documented_fault_and_variables() {
    let policy = oas(&policy("request"), &[("oas/my-spec1.json", SPEC)]).unwrap();
    let world = World::new();
    let mut ctx = json_request(&world, "POST", "/persons/13", "");
    let fault = policy.execute(&mut ctx).await.unwrap_err();
    assert_eq!(
        (fault.name.as_str(), fault.code.as_str(), fault.status),
        ("Failed", "steps.oasvalidation.Failed", 400)
    );
    let reason = r#"OASValidation OAS-1 with resource "oas://my-spec1.json": failed with reason: "[ERROR - POST operation not allowed on path '/persons/13'.: []]""#;
    assert_eq!(fault.message, reason);
    assert_eq!(text(&ctx, "fault.reason").as_deref(), Some(reason));
    assert_eq!(var(&ctx, "OASValidation.OAS-1.failed"), Value::Bool(true));
    assert_eq!(text(&ctx, "fault.category").as_deref(), Some("Step"));
    let subcategory = text(&ctx, "fault.subcategory");
    assert_eq!(subcategory.as_deref(), Some("OASValidationFailure"));
}

#[tokio::test]
async fn a_source_that_names_nothing_is_source_message_not_available() {
    let policy = oas(&policy("myMessage"), &[("oas/my-spec1.json", SPEC)]).unwrap();
    let world = World::new();
    let mut ctx = world.ctx(Message::request("GET", "/persons/1"));
    let fault = policy.execute(&mut ctx).await.unwrap_err();
    assert_eq!(fault.code, "steps.oasvalidation.SourceMessageNotAvailable");
    assert_eq!(fault.status, 500);
}

#[tokio::test]
async fn a_source_that_is_not_a_message_is_non_message_variable() {
    let policy = oas(&policy("myVar"), &[("oas/my-spec1.json", SPEC)]).unwrap();
    let world = World::new();
    let mut ctx = world.ctx(Message::request("GET", "/persons/1"));
    ctx.set("myVar", "text");
    let fault = policy.execute(&mut ctx).await.unwrap_err();
    assert_eq!(fault.code, "steps.oasvalidation.NonMessageVariable");
    assert_eq!(fault.status, 500);
}

#[tokio::test]
async fn a_message_template_chooses_the_specification_at_runtime() {
    let config = r#"<OASValidation name="OAS-1">
  <OASResource>{oas.resource.url}</OASResource>
</OASValidation>"#;
    let policy = oas(config, &[("oas/my-spec1.json", SPEC)]).unwrap();
    let world = World::new();
    let mut ctx = json_request(&world, "GET", "/persons/13", "");
    ctx.set("oas.resource.url", "oas://my-spec1.json");
    assert!(policy.execute(&mut ctx).await.is_ok());
    let mut ctx = json_request(&world, "GET", "/nobody", "");
    ctx.set("oas.resource.url", "oas://my-spec1.json");
    assert_eq!(policy.execute(&mut ctx).await.unwrap_err().status, 400);
}

#[test]
fn the_deployment_errors_name_the_documented_error() {
    let cases = [
        ("oas://missing.json", "ResourceDoesNotExist"),
        ("my-spec1.json", "BadResourceURL"),
        ("oas://my-spec1.xml", "BadResourceURL"),
        ("oas://broken.yaml", "ResourceCompileFailed"),
    ];
    let files = [
        ("oas/my-spec1.json", SPEC),
        ("oas/my-spec1.xml", "<a/>"),
        ("oas/broken.yaml", "openapi: 3.0.0\npaths: ["),
    ];
    for (url, error) in cases {
        let config = format!(
            r#"<OASValidation name="OAS-1"><OASResource>{url}</OASResource></OASValidation>"#
        );
        let refused = oas(&config, &files).err().expect("refused");
        assert!(
            refused.message.contains(error),
            "{url}: {}",
            refused.message
        );
    }
}
