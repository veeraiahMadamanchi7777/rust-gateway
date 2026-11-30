use super::flow::{DefaultFaultRule, FaultRule, Flow};
use gw_core::Element;
use gw_expr::Condition;
use std::collections::BTreeMap;

/// The client-facing side of a proxy.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProxyEndpoint {
    pub name: String,
    /// From `HTTPProxyConnection/BasePath`; may contain `*` wildcards.
    pub base_path: String,
    pub pre_flow: Flow,
    /// Conditional flows, in document order.
    pub flows: Vec<Flow>,
    pub post_flow: Flow,
    pub post_client_flow: Flow,
    /// In document order. Evaluated bottom to top on a proxy endpoint.
    pub fault_rules: Vec<FaultRule>,
    pub default_fault_rule: Option<DefaultFaultRule>,
    /// In document order; the first whose condition holds is used.
    pub route_rules: Vec<RouteRule>,
    pub properties: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RouteRule {
    pub name: String,
    pub condition: Option<Condition>,
    pub target: RouteTarget,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteTarget {
    /// A named target endpoint in the same proxy.
    Endpoint(String),
    /// A URL called directly, with no target endpoint flows.
    Url(String),
    /// A null route: no backend call is made.
    Null,
}

/// The backend-facing side of a proxy.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TargetEndpoint {
    pub name: String,
    pub pre_flow: Flow,
    pub flows: Vec<Flow>,
    pub post_flow: Flow,
    /// In document order. Evaluated top to bottom on a target endpoint.
    pub fault_rules: Vec<FaultRule>,
    pub default_fault_rule: Option<DefaultFaultRule>,
    pub connection: TargetConnection,
}

/// How the target endpoint reaches its backend. The connection element is
/// kept whole; the runtime's target module reads URL, LoadBalancer, Path,
/// SSLInfo, Properties and HealthMonitor from it.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum TargetConnection {
    /// `<HTTPTargetConnection>`
    Http(Element),
    /// `<LocalTargetConnection>`: another proxy in the same environment.
    Local(Element),
    #[default]
    None,
}
