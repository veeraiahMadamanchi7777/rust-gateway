//! AssertCondition: evaluate a condition and record whether it holds.

use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_expr::Condition;
use gw_kit::ElementReader;
use std::sync::Arc;

// Apigee documents one runtime fault, `steps.assertcondition.
// ConditionEvaluationFailed`, for a condition that cannot be evaluated.
// Here a condition is parsed when the policy is built (a bad one is a
// deployment error) and evaluation itself cannot fail, so it never occurs.

pub struct AssertCondition {
    name: String,
    condition: Condition,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let condition = Condition::parse(reader.required("Condition")?)
        .map_err(|e| reader.error("Condition", &e.message))?;
    Ok(Arc::new(AssertCondition {
        name: def.name.clone(),
        condition,
    }))
}

#[async_trait]
impl Policy for AssertCondition {
    /// A false condition is not a fault; the flow reads the truth value.
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let truth = self.condition.evaluate(ctx);
        ctx.set(&format!("assertcondition.{}.truthValue", self.name), truth);
        Ok(())
    }
}
