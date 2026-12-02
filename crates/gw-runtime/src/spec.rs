//! What a deployment is built from: plain data, produced by the bundle
//! loader and the stores (or by hand in tests).

use gw_bundle::{ApiProxy, SharedFlowBundle};

#[derive(Debug, Clone, Default)]
pub struct DeploymentSpec {
    pub organization: String,
    pub env_groups: Vec<EnvGroup>,
    pub environments: Vec<EnvironmentSpec>,
}

/// Host names that lead to the proxies of one or more environments.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnvGroup {
    pub name: String,
    pub hostnames: Vec<String>,
    pub environments: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct EnvironmentSpec {
    pub name: String,
    pub proxies: Vec<ApiProxy>,
    pub shared_flows: Vec<SharedFlowBundle>,
    pub flow_hooks: FlowHooks,
    /// The environment's resource files by `type/name`, such as
    /// `jsc/set-header.js`. A bundle's own file of the same name wins.
    pub resources: gw_bundle::Resources,
}

/// The shared flow attached to each of the four hook points, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FlowHooks {
    /// Before the proxy endpoint's request PreFlow.
    pub pre_proxy: Option<String>,
    /// Before the target endpoint's request PreFlow.
    pub pre_target: Option<String>,
    /// After the target endpoint's response PostFlow.
    pub post_target: Option<String>,
    /// After the proxy endpoint's response PostFlow, before the send.
    pub post_proxy: Option<String>,
}
