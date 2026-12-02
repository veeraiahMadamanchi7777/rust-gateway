//! Shared flows: run by name for FlowCallout policies and for flow hooks.

use super::Environment;
use crate::engine::StepRunner;
use gw_core::{Fault, MessageContext};

impl Environment {
    /// Run a shared flow deployed to this environment.
    pub async fn run_shared_flow(&self, name: &str, ctx: &mut MessageContext) -> Result<(), Fault> {
        let Some(steps) = self.shared_flows.get(name) else {
            let message = format!("Shared flow {name} is not deployed to {}", self.name);
            return Err(Fault::new(
                "SharedFlowNotFound",
                "flow.SharedFlowNotFound",
                500,
                &message,
            ));
        };
        let runner = StepRunner::new(self.observer.as_ref());
        let outer = ctx.get_flow_name();
        runner.enter(ctx, name);
        let result = runner.run(steps, ctx).await;
        ctx.set_built_in("current.flow.name", outer);
        result
    }

    /// Run the shared flow attached to a hook point, if one is.
    pub async fn run_hook(
        &self,
        hook: &Option<String>,
        ctx: &mut MessageContext,
    ) -> Result<(), Fault> {
        match hook {
            Some(shared_flow) => self.run_shared_flow(shared_flow, ctx).await,
            None => Ok(()),
        }
    }
}

trait FlowName {
    fn get_flow_name(&self) -> String;
}

impl FlowName for MessageContext {
    fn get_flow_name(&self) -> String {
        use gw_core::Variables;
        let name = self.get("current.flow.name");
        name.map(|v| v.to_string()).unwrap_or_default()
    }
}
