//! How a key value map is stored. This file is the one place that knows
//! the shape.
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

use serde_json::{json, Value as Json};

/// One key of a map with its values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub values: Vec<String>,
}

pub fn entries(body: &Json) -> Vec<Entry> {
    let list = body["entry"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    list.iter().filter_map(entry).collect()
}

fn entry(json: &Json) -> Option<Entry> {
    let text = |v: &Json| v.as_str().map(str::to_string);
    let values = match json["values"].as_array() {
        Some(values) => values.iter().filter_map(text).collect(),
        None => json["value"]
            .as_str()?
            .split(',')
            .map(str::to_string)
            .collect(),
    };
    Some(Entry {
        name: json["name"].as_str()?.to_string(),
        values,
    })
}

pub fn body(map: &str, entries: &[Entry]) -> Json {
    let entry: Vec<Json> = entries
        .iter()
        .map(|e| json!({ "name": e.name, "value": e.values.join(","), "values": e.values }))
        .collect();
    json!({ "name": map, "encrypted": true, "entry": entry })
}
