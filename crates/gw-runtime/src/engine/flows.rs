//! PreFlow, the first matching conditional flow, PostFlow.

use super::skip::skipping;
use super::step_runner::StepRunner;
use crate::deployment::compiled::{CompiledFlow, CompiledStep, FlowSet};
use gw_core::{Fault, MessageContext};

impl FlowSet {
    /// The first conditional flow whose condition holds; one without a
    /// condition always does. Chosen once, on the request path, and used
    /// for the response path too.
    pub fn select(&self, ctx: &MessageContext) -> Option<usize> {
        let holds = |flow: &CompiledFlow| flow.condition.as_ref().is_none_or(|c| c.evaluate(ctx));
        self.conditional.iter().position(holds)
    }

    fn in_order(&self, chosen: Option<usize>) -> impl Iterator<Item = &CompiledFlow> {
        let conditional = chosen.map(|index| &self.conditional[index]);
        [Some(&self.pre), conditional, Some(&self.post)]
            .into_iter()
            .flatten()
    }

    pub async fn request(
        &self,
        runner: StepRunner<'_>,
        chosen: Option<usize>,
        ctx: &mut MessageContext,
    ) -> Result<(), Fault> {
        for flow in self.in_order(chosen) {
            if skipping(ctx) {
                break;
            }
            run(runner, &flow.name, &flow.request, ctx).await?;
        }
        Ok(())
    }

    pub async fn response(
        &self,
        runner: StepRunner<'_>,
        chosen: Option<usize>,
        ctx: &mut MessageContext,
    ) -> Result<(), Fault> {
        for flow in self.in_order(chosen) {
            run(runner, &flow.name, &flow.response, ctx).await?;
        }
        Ok(())
    }
}

async fn run(
    runner: StepRunner<'_>,
    name: &str,
    steps: &[CompiledStep],
    ctx: &mut MessageContext,
) -> Result<(), Fault> {
    runner.enter(ctx, name);
    runner.run(steps, ctx).await
}
