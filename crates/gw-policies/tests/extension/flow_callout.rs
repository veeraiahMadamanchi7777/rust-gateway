use crate::medext_support::fakes::{FakeFlows, Fakes};
use crate::medext_support::{config_error, policy, var};
use gw_core::{Fault, Value, Variables};
use std::sync::Arc;

fn fakes(flows: FakeFlows) -> Fakes {
    Fakes {
        flows: Arc::new(flows),
        ..Default::default()
    }
}

#[tokio::test]
async fn the_named_shared_flow_runs_on_the_same_context() {
    let fakes = fakes(FakeFlows::default());
    let mut ctx = fakes.ctx();
    policy("flow_callout/simple.xml")
        .execute(&mut ctx)
        .await
        .unwrap();
    let calls = fakes.flows.calls.lock().unwrap();
    assert_eq!(calls[0].0, "thereferencedsharedflowbundle");
    assert_eq!(ctx.get("sharedflow.ran"), Some(Value::Bool(true)));
}

#[tokio::test]
async fn parameters_are_variables_only_while_the_shared_flow_runs() {
    let watch = ["input", "outputVariable", "key", "templated"];
    let fakes = fakes(FakeFlows {
        watch: watch.map(String::from).to_vec(),
        ..Default::default()
    });
    let mut ctx = fakes.ctx();
    ctx.set("input", "set before the callout");
    policy("flow_callout/parameters.xml")
        .execute(&mut ctx)
        .await
        .unwrap();
    let calls = fakes.flows.calls.lock().unwrap();
    let seen: Vec<_> = calls[0].1.iter().map(|v| v.as_deref()).collect();
    let expected = ["Gladys Kravitz", "string.handler.output", "abc", "GET it"];
    assert_eq!(seen, expected.map(Some));
    assert_eq!(
        var(&ctx, "input").as_deref(),
        Some("set before the callout")
    );
    assert_eq!(var(&ctx, "outputVariable"), None);
}

#[tokio::test]
async fn a_fault_in_the_shared_flow_fails_the_policy() {
    let not_found = Fault::new(
        "SharedFlowNotFound",
        "flow.SharedFlowNotFound",
        500,
        "Shared Flow thereferencedsharedflowbundle Not Found",
    );
    let fakes = fakes(FakeFlows {
        fail_with: Some(not_found),
        ..Default::default()
    });
    let mut ctx = fakes.ctx();
    let fault = policy("flow_callout/simple.xml")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    assert_eq!(fault.code, "flow.SharedFlowNotFound");
    assert_eq!(fault.status, 500);
}

#[test]
fn the_shared_flow_bundle_is_required() {
    let error = config_error("flow_callout/no_bundle.xml");
    assert!(error.contains("<SharedFlowBundle>"), "{error}");
}
