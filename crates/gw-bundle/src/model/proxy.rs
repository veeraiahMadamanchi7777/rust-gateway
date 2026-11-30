use super::endpoint::{ProxyEndpoint, TargetEndpoint};
use super::flow::Step;
use gw_core::PolicyDef;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Resource files by path inside `resources/`, such as `jsc/set-headers.js`.
pub type Resources = Arc<BTreeMap<String, Vec<u8>>>;

/// A loaded `apiproxy/` bundle.
#[derive(Debug, Clone, Default)]
pub struct ApiProxy {
    pub name: String,
    pub revision: String,
    pub proxy_endpoints: Vec<ProxyEndpoint>,
    pub target_endpoints: Vec<TargetEndpoint>,
    /// Policies by name.
    pub policies: BTreeMap<String, PolicyDef>,
    pub resources: Resources,
}

/// A loaded `sharedflowbundle/` bundle.
#[derive(Debug, Clone, Default)]
pub struct SharedFlowBundle {
    pub name: String,
    pub revision: String,
    pub flows: Vec<SharedFlow>,
    pub policies: BTreeMap<String, PolicyDef>,
    pub resources: Resources,
}

/// One `<SharedFlow>`: a plain list of steps.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SharedFlow {
    pub name: String,
    pub steps: Vec<Step>,
}
