//! Shared flows: run by name for FlowCallout policies and for flow hooks.

use super::step_runner::StepRunner;
use crate::deployment::Environment;
use async_trait::async_trait;
use gw_core::ports::FlowInvoker;
use gw_core::{Fault, MessageContext};
use std::sync::Weak;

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

/// The `FlowInvoker` handed to policies. It points at the environment of
/// the snapshot it was built for, so a request keeps one consistent view.
pub struct EnvInvoker(pub Weak<Environment>);

#[async_trait]
impl FlowInvoker for EnvInvoker {
    async fn invoke(&self, shared_flow: &str, ctx: &mut MessageContext) -> Result<(), Fault> {
        let Some(env) = self.0.upgrade() else {
            let message = "the deployment was replaced";
            return Err(Fault::new("Undeployed", "flow.Undeployed", 503, message));
        };
        env.run_shared_flow(shared_flow, ctx).await
    }

    async fn call_proxy(
        &self,
        target: &gw_core::ports::LocalProxy,
        request: gw_core::Message,
    ) -> Result<gw_core::Message, Fault> {
        use crate::target::LocalTarget;
        use gw_core::ports::LocalProxy;
        let Some(env) = self.0.upgrade() else {
            let message = "the deployment was replaced";
            return Err(Fault::new("Undeployed", "flow.Undeployed", 503, message));
        };
        // The names are already resolved (Apigee names hold no braces), so
        // as templates they stand for themselves.
        let literal = |text: &str| gw_expr::Template::parse(text);
        let fault =
            |e: gw_expr::TemplateError| Fault::new("Invalid", "flow.Invalid", 500, &e.message);
        let local = match target {
            LocalProxy::Named { proxy, endpoint } => LocalTarget::Proxy {
                proxy: literal(proxy).map_err(fault)?,
                endpoint: endpoint
                    .as_deref()
                    .map(literal)
                    .transpose()
                    .map_err(fault)?,
            },
            LocalProxy::Path(path) => LocalTarget::Path(literal(path).map_err(fault)?),
        };
        local.call(&env, request).await
    }
}
