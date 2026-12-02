use serde::{Deserialize, Serialize};
use serde_json::Value;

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
    pub more: serde_json::Map<String, Value>,
}

impl Environment {
    /// The value of `properties.property[name]`, as written.
    pub fn property(&self, name: &str) -> Option<&Value> {
        let list = self.more.get("properties")?.get("property")?.as_array()?;
        let found = list
            .iter()
            .find(|p| p.get("name") == Some(&Value::from(name)));
        found?.get("value")
    }

    /// A property read as a flag: `true` / `false`, bare or as a string.
    pub fn flag(&self, name: &str) -> Option<bool> {
        match self.property(name)? {
            Value::Bool(flag) => Some(*flag),
            Value::String(text) => Some(text.trim().eq_ignore_ascii_case("true")),
            _ => None,
        }
    }
}
