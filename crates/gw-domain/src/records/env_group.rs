use serde::{Deserialize, Serialize};

/// Host names that lead to the environments attached to the group
/// (Apigee `EnvironmentGroup`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EnvGroup {
    pub name: String,
    pub hostnames: Vec<String>,
    pub created_at: String,
    pub last_modified_at: String,
    pub state: String,
}

/// An environment attached to a group (Apigee
/// `EnvironmentGroupAttachment`). `envgroup` is not in Apigee's resource:
/// records are not nested, so the attachment names its group.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Attachment {
    pub name: String,
    pub environment: String,
    pub envgroup: String,
    pub created_at: String,
}

impl Attachment {
    /// The record name of the attachment of `env` to `group`.
    pub fn record_name(group: &str, env: &str) -> String {
        format!("{group}.{env}")
    }
}
