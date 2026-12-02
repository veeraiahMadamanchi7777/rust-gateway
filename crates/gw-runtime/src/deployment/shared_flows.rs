//! Shared flows: run by name for FlowCallout policies and for flow hooks.

use super::Environment;
use crate::engine::StepRunner;
use gw_core::{Fault, MessageContext};

const FLOW_HOOK_NAME: &str = "apigee.edge.flowhook.name";
const SHARED_FLOW_NAME: &str = "apigee.edge.sharedflow.name";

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

    /// Run the shared flow attached to a hook point, if one is. While it
    /// runs, `apigee.edge.flowhook.name` is the hook's name (such as
    /// `PreProxyFlowHook`) and `apigee.edge.sharedflow.name` the shared
    /// flow's; both are restored afterwards.
    pub async fn run_hook(
        &self,
        (point, hook): (&str, &Option<String>),
        ctx: &mut MessageContext,
    ) -> Result<(), Fault> {
        use gw_core::Variables;
        let Some(shared_flow) = hook else {
            return Ok(());
        };
        let before = [FLOW_HOOK_NAME, SHARED_FLOW_NAME].map(|name| (name, ctx.get(name)));
        ctx.set(FLOW_HOOK_NAME, point);
        ctx.set(SHARED_FLOW_NAME, shared_flow.as_str());
        let result = self.run_shared_flow(shared_flow, ctx).await;
        for (name, value) in before {
            match value {
                Some(value) => ctx.set(name, value),
                None => ctx.remove(name),
            }
        }
        result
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
