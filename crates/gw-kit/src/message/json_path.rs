//! JSONPath (RFC 9535, the `serde_json_path` crate): the one engine both
//! ExtractVariables and RegularExpressionProtection use. Filters,
//! slices and functions are accepted.

use serde_json::Value;

/// A parsed path, ready to select values from a document.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonPath(serde_json_path::JsonPath);

impl JsonPath {
    pub fn parse(source: &str) -> Result<JsonPath, String> {
        let parsed = serde_json_path::JsonPath::parse(source.trim());
        parsed.map(JsonPath).map_err(|e| e.to_string())
    }

    /// Every value the path selects, in document order.
    pub fn select<'a>(&self, document: &'a Value) -> Vec<&'a Value> {
        self.0.query(document).all()
    }

    /// The compiled path, for callers that need the crate's own API.
    pub fn inner(&self) -> &serde_json_path::JsonPath {
        &self.0
    }
}
