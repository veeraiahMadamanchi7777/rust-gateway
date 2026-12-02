//! The operation's `security` requirements, as far as Apigee's page
//! supports them ("Security scheme object": `type` apiKey or http, `in`
//! header or query, `name`). One requirement of the list must be met: an
//! apiKey scheme by its header or query parameter being present, an http
//! scheme by an `Authorization` header. Requirements set at the document
//! level are not enforced (the page's note on `<OASResource>`). Other
//! scheme types and an apiKey in a cookie are not checked.

use super::super::spec::Spec;
use super::operation::Operation;
use gw_core::Message;
use serde_json::Value;

pub fn validate(spec: &Spec, op: &Operation, message: &Message) -> Result<(), String> {
    let Some(requirements) = op.op.get("security").and_then(Value::as_array) else {
        return Ok(());
    };
    let met = |requirement: &Value| {
        let names = requirement.as_object().into_iter().flat_map(|r| r.keys());
        names.into_iter().all(|name| satisfied(spec, name, message))
    };
    if requirements.is_empty() || requirements.iter().any(met) {
        return Ok(());
    }
    Err(format!(
        "No security credentials were found for the operation on path '{}'.",
        op.template
    ))
}

fn scheme<'a>(spec: &'a Spec, name: &str) -> Option<&'a Value> {
    let schemes = spec.doc.pointer("/components/securitySchemes")?;
    Some(spec.deref(schemes.get(name)?))
}

fn satisfied(spec: &Spec, name: &str, message: &Message) -> bool {
    let Some(scheme) = scheme(spec, name) else {
        return false;
    };
    let field = |key: &str| scheme.get(key).and_then(Value::as_str).unwrap_or_default();
    match (field("type"), field("in")) {
        ("http", _) => message.headers.get("Authorization").is_some(),
        ("apiKey", "header") => message.headers.get(field("name")).is_some(),
        ("apiKey", "query") => message.query.iter().any(|(n, _)| n == field("name")),
        _ => true,
    }
}

/// The parameters apiKey schemes of the document read, as
/// `(location, name)`: they count as defined parameters.
pub fn api_key_names(spec: &Spec) -> Vec<(String, String)> {
    let Some(schemes) = spec
        .doc
        .pointer("/components/securitySchemes")
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    schemes
        .values()
        .map(|scheme| spec.deref(scheme))
        .filter(|scheme| scheme.get("type").and_then(Value::as_str) == Some("apiKey"))
        .filter_map(|scheme| {
            let location = scheme.get("in")?.as_str()?.to_string();
            let name = scheme.get("name")?.as_str()?.to_string();
            Some((location, name))
        })
        .collect()
}
