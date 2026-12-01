use serde::{Deserialize, Serialize};

/// An environment (Apigee `Environment`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Environment {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub created_at: String,
    pub last_modified_at: String,
    /// Always `ACTIVE` here.
    pub state: String,
    /// Every other field of Apigee's `Environment` (`properties`,
    /// `deploymentType`, `nodeConfig`, ...), kept as given.
    #[serde(flatten)]
    pub more: serde_json::Map<String, serde_json::Value>,
}
