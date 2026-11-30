use crate::medext_support::{ctx, policy, var};
use gw_core::{Value, Variables};

#[tokio::test]
async fn the_fault_carries_the_configured_response() {
    let mut ctx = ctx();
    let fault = policy("raise_fault/fault_response.xml")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    assert_eq!(fault.name, "RaiseFault");
    assert_eq!(fault.code, "steps.raisefault.RaiseFault");
    assert_eq!(fault.status, 400);
    assert_eq!(fault.policy.as_deref(), Some("RF-Error-MissingQueryParam"));
    let response = fault.response.expect("a fault response");
    assert_eq!(response.status, 400);
    assert_eq!(response.reason, "Bad Request");
    assert_eq!(
        response.headers.get("content-type"),
        Some("application/json")
    );
    assert_eq!(response.headers.get("User-Agent"), Some("curl/8"));
    assert_eq!(response.headers.get("X-Missing"), Some("[]"));
    assert!(response.content().ends_with(r#"queryparam. 42"}}"#));
    assert_eq!(var(&ctx, "myFaultVar").as_deref(), Some("42"));
    assert_eq!(
        ctx.get("raisefault.RF-Error-MissingQueryParam.failed"),
        Some(Value::Bool(true))
    );
    assert!(ctx.messages.is_empty(), "no scratch message is left behind");
}

#[tokio::test]
async fn without_a_fault_response_the_default_error_is_a_500() {
    let mut ctx = ctx();
    let fault = policy("raise_fault/bare.xml")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    assert_eq!(fault.status, 500);
    assert_eq!(fault.message, "Raising fault. Fault name : Raise-Fault-1");
    assert!(fault.response.is_none());
}

#[tokio::test]
async fn short_fault_reason_is_just_the_policy_name() {
    let mut ctx = ctx();
    let fault = policy("raise_fault/short_reason.xml")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    assert_eq!(fault.message, "Raise-Fault-1");
}
