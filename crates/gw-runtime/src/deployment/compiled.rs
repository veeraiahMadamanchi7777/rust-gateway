//! A bundle after compilation: every step holds its built policy.

use super::proxy_properties::ProxyProperties;
use crate::router::BasePath;
use crate::target::{Connection, HttpTarget};
use gw_core::Policy;
use gw_expr::Condition;
use std::sync::Arc;

pub struct CompiledStep {
    pub name: String,
    pub condition: Option<Condition>,
    pub policy: Arc<dyn Policy>,
    pub enabled: bool,
    pub continue_on_error: bool,
}

pub struct CompiledFlow {
    pub name: String,
    pub condition: Option<Condition>,
    pub request: Vec<CompiledStep>,
    pub response: Vec<CompiledStep>,
}

/// PreFlow, the conditional flows and PostFlow of one endpoint.
pub struct FlowSet {
    pub pre: CompiledFlow,
    pub conditional: Vec<CompiledFlow>,
    pub post: CompiledFlow,
}

pub struct CompiledFaultRule {
    pub name: String,
    pub condition: Option<Condition>,
    pub steps: Vec<CompiledStep>,
}

pub struct CompiledDefaultRule {
    pub name: String,
    pub steps: Vec<CompiledStep>,
    pub always_enforce: bool,
}

pub struct FaultHandling {
    /// In document order.
    pub rules: Vec<CompiledFaultRule>,
    pub default: Option<CompiledDefaultRule>,
}

pub enum Destination {
    /// Index into the proxy's target endpoints.
    Endpoint(usize),
    /// A URL called directly, with no target endpoint flows.
    Url(Box<HttpTarget>),
    Null,
}

pub struct CompiledRoute {
    pub name: String,
    pub condition: Option<Condition>,
    pub destination: Destination,
}

pub struct CompiledProxyEndpoint {
    pub name: String,
    pub base_path: String,
    pub pattern: BasePath,
    pub flows: FlowSet,
    pub post_client: Vec<CompiledStep>,
    pub faults: FaultHandling,
    pub routes: Vec<CompiledRoute>,
    pub properties: ProxyProperties,
}

pub struct CompiledTargetEndpoint {
    pub name: String,
    pub flows: FlowSet,
    pub faults: FaultHandling,
    pub connection: Connection,
}

pub struct CompiledProxy {
    pub name: String,
    pub revision: String,
    pub proxy_endpoints: Vec<CompiledProxyEndpoint>,
    pub target_endpoints: Vec<CompiledTargetEndpoint>,
}
