use crate::medext_support::fakes::Fakes;
use crate::medext_support::{config_error, policy, var};
use gw_core::ports::HttpError;
use gw_core::{Message, Value, Variables};
use std::time::Duration;

#[tokio::test]
async fn an_error_status_from_the_service_is_execution_failed() {
    let fakes = Fakes::default();
    *fakes.http.reply.lock().unwrap() = Ok(Message::response(503));
    let mut ctx = fakes.ctx();
    ctx.set("resource", "users");
    let fault = policy("service_callout/inline.xml")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    assert_eq!(fault.name, "ExecutionFailed");
    assert_eq!(fault.code, "steps.servicecallout.ExecutionFailed");
    assert_eq!(fault.status, 500);
    assert_eq!(
        ctx.get("servicecallout.SC-GetUserData.failed"),
        Some(Value::Bool(true))
    );
    assert_eq!(
        ctx.get("calloutResponse.status.code"),
        Some(Value::Int(503)),
        "the response is still available to fault rules"
    );
}

#[tokio::test]
async fn a_timeout_or_an_unresolved_variable_is_execution_failed() {
    let fakes = Fakes::default();
    let timeout = HttpError::Timeout(Duration::from_millis(30000));
    *fakes.http.reply.lock().unwrap() = Err(timeout);
    let mut ctx = fakes.ctx();
    ctx.set("resource", "users");
    let fault = policy("service_callout/inline.xml")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    assert_eq!(fault.code, "steps.servicecallout.ExecutionFailed");
    assert!(fault.message.contains("timed out"), "{}", fault.message);

    let fault = policy("service_callout/unresolved.xml")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    assert_eq!(fault.code, "steps.servicecallout.ExecutionFailed");
    assert!(
        fault.message.contains("no.such.variable"),
        "{}",
        fault.message
    );
}

#[tokio::test]
async fn the_request_variable_must_be_a_request_message() {
    let fakes = Fakes::default();
    let callout = policy("service_callout/variable.xml");
    let mut ctx = fakes.ctx();
    ctx.set("myRequest", "a string");
    let fault = callout.execute(&mut ctx).await.unwrap_err();
    assert_eq!(
        fault.code,
        "steps.servicecallout.RequestVariableNotMessageType"
    );
    let mut ctx = fakes.ctx();
    ctx.messages
        .insert("myRequest".into(), Message::response(200));
    let fault = callout.execute(&mut ctx).await.unwrap_err();
    assert_eq!(
        fault.code,
        "steps.servicecallout.RequestVariableNotRequestMessageType"
    );
    assert_eq!(fault.status, 500);
    assert_eq!(
        var(&ctx, "servicecallout.SC-Variable.failed").as_deref(),
        Some("true")
    );
}

#[test]
fn deployment_errors_name_the_documented_problem() {
    for (file, error) in [
        ("url_missing", "URLMissing"),
        ("connection_missing", "ConnectionInfoMissing"),
        ("bad_timeout", "InvalidTimeoutValue"),
    ] {
        let message = config_error(&format!("service_callout/{file}.xml"));
        assert!(message.contains(error), "{file}: {message}");
    }
}
