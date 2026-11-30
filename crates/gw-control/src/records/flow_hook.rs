use serde::{Deserialize, Serialize};

/// The four hook points, as Apigee names them.
pub const HOOK_POINTS: [&str; 4] = [
    "PreProxyFlowHook",
    "PreTargetFlowHook",
    "PostTargetFlowHook",
    "PostProxyFlowHook",
];

/// A shared flow attached to a hook point of an environment (Apigee
/// `FlowHook`). The record name is the hook point.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FlowHook {
    pub flow_hook_point: String,
    pub shared_flow: String,
    pub description: String,
    pub continue_on_error: bool,
}
