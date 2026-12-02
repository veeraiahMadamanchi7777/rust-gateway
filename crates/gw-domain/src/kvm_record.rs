//! How a key value map is stored: the one place that knows the shape.
//! The KeyValueMapOperations policy and the management API both use it.
//!
//! A map is one `EntityKind::KeyValueMap` record named after the map, in
//! the scope the policy's `<Scope>` selects:
//!
//! | `<Scope>`      | Record scope                   | Record name            |
//! |----------------|--------------------------------|------------------------|
//! | `organization` | `Scope::Organization`          | map name               |
//! | `environment`  | `Scope::Environment(env)`      | map name               |
//! | `apiproxy`     | `Scope::Proxy(apiproxy.name)`  | map name               |
//! | `policy`       | `Scope::Proxy(apiproxy.name)`  | `<map>.rev<revision>`  |
//!
//! The body follows Apigee's management API, plus a `values` array:
//!
//! ```json
//! {
//!   "name": "urlMapper",
//!   "encrypted": true,
//!   "entry": [
//!     { "name": "key1", "value": "v1,v2", "values": ["v1", "v2"] }
//!   ]
//! }
//! ```
//!
//! `value` is the comma-joined form Apigee shows; `values` keeps each value
//! intact when one contains a comma. A record written by other tooling
//! with only `value` is read by splitting it on commas.

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

/// One entry of a stored map.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KvmEntry {
    pub name: String,
    pub value: String,
    /// One item per value, so a value may hold commas.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
}

impl KvmEntry {
    /// An entry with one value.
    pub fn new(name: &str, value: &str) -> Self {
        KvmEntry::with_values(name, vec![value.to_string()])
    }

    /// An entry with several values; `value` is their comma-joined form.
    pub fn with_values(name: &str, values: Vec<String>) -> Self {
        KvmEntry {
            name: name.into(),
            value: values.join(","),
            values,
        }
    }

    /// The values, split from `value` when the record has no `values`.
    pub fn values(&self) -> Vec<String> {
        if self.values.is_empty() {
            return self.value.split(',').map(str::to_string).collect();
        }
        self.values.clone()
    }

    /// The entry as the management API shows it.
    pub fn shown(&self) -> Json {
        serde_json::json!({ "name": self.name, "value": self.value })
    }
}

/// A stored map.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KvmRecord {
    pub name: String,
    pub encrypted: bool,
    pub entry: Vec<KvmEntry>,
}

impl KvmRecord {
    /// An encrypted map, as Apigee creates them.
    pub fn new(name: &str, entry: Vec<KvmEntry>) -> Self {
        KvmRecord {
            name: name.into(),
            encrypted: true,
            entry,
        }
    }

    /// The record in `body`; entries that do not decode are left out.
    pub fn parse(body: &Json) -> Self {
        let entries = body["entry"].as_array().map(Vec::as_slice);
        let entry = entries.unwrap_or_default().iter().filter_map(entry);
        KvmRecord {
            name: body["name"].as_str().unwrap_or_default().to_string(),
            encrypted: body["encrypted"].as_bool().unwrap_or(false),
            entry: entry.collect(),
        }
    }

    pub fn to_json(&self) -> Json {
        serde_json::to_value(self).unwrap_or_default()
    }
}

fn entry(json: &Json) -> Option<KvmEntry> {
    let name = json["name"].as_str()?;
    let values = match json["values"].as_array() {
        Some(values) => values.iter().filter_map(|v| v.as_str()).map(str::to_string),
        None => return Some(KvmEntry::with_values(name, split(json["value"].as_str()?))),
    };
    Some(KvmEntry::with_values(name, values.collect()))
}

fn split(value: &str) -> Vec<String> {
    value.split(',').map(str::to_string).collect()
}
