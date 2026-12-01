use gw_core::{Message, MessageContext, Value, Variables};
use gw_kit::FaultSpec;

const UNRESOLVED: FaultSpec = FaultSpec::from_code(
    "steps.assignmessage.UnresolvedVariable",
    500,
    "AssignMessage[{policy}]: unresolved variable {0}",
);

#[test]
fn a_fault_takes_name_code_status_and_message_from_its_definition() {
    let fault = UNRESOLVED.fault("AM-1", &["foo.bar"]);
    assert_eq!(fault.name, "UnresolvedVariable");
    assert_eq!(fault.code, "steps.assignmessage.UnresolvedVariable");
    assert_eq!(fault.status, 500);
    assert_eq!(
        fault.message,
        "AssignMessage[AM-1]: unresolved variable foo.bar"
    );
    assert_eq!(fault.policy.as_deref(), Some("AM-1"));
}

#[test]
fn raising_sets_the_policy_failed_variable() {
    let mut ctx = MessageContext::new(Message::request("GET", "/"));
    let fault = UNRESOLVED.raise(&mut ctx, "AM-1", &["x"]);
    assert_eq!(fault.name, "UnresolvedVariable");
    assert_eq!(
        ctx.get("assignmessage.AM-1.failed"),
        Some(Value::Bool(true))
    );
}
