use crate::medext_support::{config_error, ctx, policy};
use gw_core::{Value, Variables};

#[tokio::test]
async fn the_truth_value_variable_records_the_result() {
    let assert = policy("assert_condition/claim.xml");
    let mut ctx = ctx();
    ctx.set("claimAmount", 500);
    assert.execute(&mut ctx).await.unwrap();
    let truth = "assertcondition.MyAssertCondition.truthValue";
    assert_eq!(ctx.get(truth), Some(Value::Bool(true)));
    ctx.set("claimAmount", 1200);
    assert.execute(&mut ctx).await.unwrap();
    assert_eq!(ctx.get(truth), Some(Value::Bool(false)));
}

#[test]
fn a_missing_or_malformed_condition_is_a_deployment_error() {
    let bad = config_error("assert_condition/bad.xml");
    assert!(
        bad.contains("AC-bad") && bad.contains("<Condition>"),
        "{bad}"
    );
    let missing = config_error("assert_condition/missing.xml");
    assert!(missing.contains("<Condition>"), "{missing}");
}
