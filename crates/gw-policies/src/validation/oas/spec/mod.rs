//! An OpenAPI 3.0 specification, parsed and checked once when the proxy is
//! deployed.

mod parse;
mod patterns;
pub mod pointer;

use patterns::Patterns;
use serde_json::Value;

pub struct Spec {
    pub doc: Value,
    pub patterns: Patterns,
}

impl Spec {
    /// Parse and check a document; the error is why it is not a usable
    /// OpenAPI 3.0 specification (Apigee's `ResourceCompileFailed`).
    pub fn compile(bytes: &[u8], json: bool) -> Result<Spec, String> {
        let doc = parse::document(bytes, json)?;
        version(&doc)?;
        if !doc.get("paths").is_some_and(Value::is_object) {
            return Err("the document has no `paths` object".to_string());
        }
        references(&doc, &doc)?;
        let mut patterns = Patterns::default();
        patterns.collect(&doc)?;
        Ok(Spec { doc, patterns })
    }
}

fn version(doc: &Value) -> Result<(), String> {
    match doc.get("openapi").and_then(Value::as_str) {
        Some(v) if v.starts_with("3.0.") => Ok(()),
        Some(v) => Err(format!("`openapi: {v}` is not OpenAPI 3.0")),
        None => Err("the document has no `openapi: 3.0.x` field".to_string()),
    }
}

/// Every `$ref` must point inside the document, at something that exists:
/// no other file or URL is ever read.
fn references(doc: &Value, node: &Value) -> Result<(), String> {
    match node {
        Value::Array(items) => items.iter().try_for_each(|item| references(doc, item)),
        Value::Object(map) => map
            .iter()
            .try_for_each(|(key, value)| match (key.as_str(), value) {
                ("$ref", Value::String(target)) if !target.starts_with('#') => {
                    Err(format!("`$ref: {target}` points outside the document"))
                }
                ("$ref", Value::String(target)) if pointer::resolve(doc, target).is_none() => {
                    Err(format!("`$ref: {target}` does not resolve"))
                }
                _ => references(doc, value),
            }),
        _ => Ok(()),
    }
}

/// Decode `%XX` escapes, keeping `+` (it is not a space in a path).
pub fn percent_decode(text: &str) -> String {
    gw_core::url_code::decode(&text.replace('+', "%2B"))
}
