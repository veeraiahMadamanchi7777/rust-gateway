//! The flow hooks of an environment.

use super::StoreLoader;
use crate::records::FlowHook;
use gw_core::ports::{EntityKind, Scope};
use gw_runtime::{FlowHooks, LoadError};

impl StoreLoader {
    pub(crate) async fn flow_hooks(&self, env: &str) -> Result<FlowHooks, LoadError> {
        let scope = Scope::Environment(env.to_string());
        let mut hooks = FlowHooks::default();
        for (point, hook) in self.list::<FlowHook>(&scope, EntityKind::FlowHook).await? {
            let shared_flow = Some(hook.shared_flow).filter(|s| !s.is_empty());
            let slot = match point.as_str() {
                "PreProxyFlowHook" => &mut hooks.pre_proxy,
                "PreTargetFlowHook" => &mut hooks.pre_target,
                "PostTargetFlowHook" => &mut hooks.post_target,
                "PostProxyFlowHook" => &mut hooks.post_proxy,
                _ => continue,
            };
            *slot = shared_flow;
        }
        Ok(hooks)
    }
}
