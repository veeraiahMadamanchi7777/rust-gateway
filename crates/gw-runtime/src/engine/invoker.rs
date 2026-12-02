//! The `FlowInvoker` policies use to run shared flows and to call proxies.

use crate::deployment::Environment;
use async_trait::async_trait;
use gw_core::ports::FlowInvoker;
use gw_core::{Fault, MessageContext};
use std::sync::Weak;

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
