//! What the runtime knows about the request it is processing: where it
//! was deployed, its id and where in the flow order it is. The runtime
//! sets it; the built-in variables `organization.name`,
//! `environment.name`, `apiproxy.name`, `apiproxy.revision`, `proxy.name`
//! and `messageid` are read from it, and a bundle cannot change them.

/// Where in the documented flow order a request is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowStage {
    ProxyRequest,
    TargetRequest,
    TargetResponse,
    ProxyResponse,
}

impl FlowStage {
    /// The name a script sees as `context.flow`.
    pub fn name(self) -> &'static str {
        match self {
            FlowStage::ProxyRequest => "PROXY_REQ_FLOW",
            FlowStage::TargetRequest => "TARGET_REQ_FLOW",
            FlowStage::TargetResponse => "TARGET_RESP_FLOW",
            FlowStage::ProxyResponse => "PROXY_RESP_FLOW",
        }
    }

    pub fn in_target(self) -> bool {
        matches!(self, FlowStage::TargetRequest | FlowStage::TargetResponse)
    }
}

/// The deployment a request runs in and the request's own id. An empty
/// field is unset: its variable resolves to nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RequestInfo {
    pub organization: String,
    pub environment: String,
    /// `apiproxy.name`.
    pub proxy: String,
    pub revision: String,
    /// The proxy endpoint, `proxy.name`.
    pub endpoint: String,
    pub message_id: String,
    pub stage: Option<FlowStage>,
}

impl RequestInfo {
    /// The field behind a built-in variable name.
    pub(crate) fn field(&self, name: &str) -> Option<&String> {
        match name {
            "organization.name" => Some(&self.organization),
            "environment.name" => Some(&self.environment),
            "apiproxy.name" => Some(&self.proxy),
            "apiproxy.revision" => Some(&self.revision),
            "proxy.name" => Some(&self.endpoint),
            "messageid" => Some(&self.message_id),
            _ => None,
        }
    }

    pub(crate) fn field_mut(&mut self, name: &str) -> Option<&mut String> {
        match name {
            "organization.name" => Some(&mut self.organization),
            "environment.name" => Some(&mut self.environment),
            "apiproxy.name" => Some(&mut self.proxy),
            "apiproxy.revision" => Some(&mut self.revision),
            "proxy.name" => Some(&mut self.endpoint),
            "messageid" => Some(&mut self.message_id),
            _ => None,
        }
    }
}
