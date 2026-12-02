//! The one pipeline that runs steps. Flows, fault rules, shared flows and
//! flow hooks are all just lists of steps handed to it.

use super::skip::skipping;
use crate::deployment::compiled::CompiledStep;
use gw_core::{Fault, FlowObserver, MessageContext};

#[derive(Clone, Copy)]
pub struct StepRunner<'a> {
    observer: &'a dyn FlowObserver,
}

impl<'a> StepRunner<'a> {
    pub fn new(observer: &'a dyn FlowObserver) -> Self {
        StepRunner { observer }
    }

    /// Tell the observer a flow starts, and name it in `current.flow.name`.
    pub fn enter(&self, ctx: &mut MessageContext, flow: &str) {
        ctx.set_built_in("current.flow.name", flow);
        self.observer.flow_entered(ctx, flow);
    }

    /// Run the steps in order. A disabled step or one whose condition is
    /// false is skipped; a fault stops the list unless the policy has
    /// `continueOnError`. A step that responds at once (`respond_now`) ends it.
    pub async fn run(&self, steps: &[CompiledStep], ctx: &mut MessageContext) -> Result<(), Fault> {
        for step in steps {
            if !applies(step, ctx) {
                self.observer.step_skipped(ctx, &step.name);
                continue;
            }
            let result = step.policy.execute(ctx).await;
            let result = result.map_err(|fault| named(fault, &step.name));
            self.observer
                .step_finished(ctx, &step.name, result.as_ref().map(|_| ()));
            match result {
                Err(fault) if !step.continue_on_error => return Err(fault),
                _ if skipping(ctx) => return Ok(()),
                _ => {}
            }
        }
        Ok(())
    }
}

fn applies(step: &CompiledStep, ctx: &MessageContext) -> bool {
    step.enabled && step.condition.as_ref().is_none_or(|c| c.evaluate(ctx))
}

fn named(fault: Fault, policy: &str) -> Fault {
    match fault.policy {
        Some(_) => fault,
        None => fault.from_policy(policy),
    }
}
