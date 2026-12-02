//! Request validators: the one a method names
//! (`x-amazon-apigateway-request-validator`, or the API's) becomes a
//! `request-validator` plugin of its route, which checks the request
//! against the API's own definition. That definition is written to the
//! bundle's `resources/oas` as OpenAPI 3.0 (a Swagger 2.0 input has been
//! converted already), without the AWS extensions and without the
//! security requirements, which the authorization steps check.

use super::server::ApiSeen;
use crate::model::{Plugin, Scope};
use serde_json::{json, Map, Value};

/// The validator of a method, as a plugin of its route; `None` when the
/// method and the API name none.
pub fn plugin(api: &ApiSeen, route: &str, label: &str, own: Option<Value>) -> Option<Plugin> {
    let name = own.as_ref().and_then(Value::as_str).map(str::to_string);
    let name = name.or_else(|| api.validator.clone())?;
    let defined = &api.validators[&name];
    let config = json!({
        "validator": name,
        "defined": !defined.is_null(),
        "validateRequestBody": defined["validateRequestBody"] == true,
        "validateRequestParameters": defined["validateRequestParameters"] == true,
        "resource": file_name(&api.name),
        "openapi": version(&api.openapi),
    });
    Some(Plugin {
        label: format!("request validator `{name}` (`{label}`)"),
        name: "request-validator".into(),
        scope: Scope::Route(api.name.clone(), route.to_string()),
        consumer: None,
        config,
        order: 0,
    })
}

/// The version the copy says: `3.0` (as SAM writes it) is written
/// `3.0.1`, as the policy reads only `3.0.x`.
fn version(found: &str) -> String {
    match found {
        "3" | "3.0" => "3.0.1".into(),
        other => other.to_string(),
    }
}

/// The file the definition is written to, under `resources/oas`.
pub fn file_name(api: &str) -> String {
    format!("{api}.json")
}

/// The bundle path of the API's definition.
pub fn path(api: &str) -> String {
    format!("{api}/apiproxy/resources/oas/{}", file_name(api))
}

const VERBS: [&str; 7] = ["get", "put", "post", "delete", "options", "head", "patch"];

/// A path item with `x-amazon-apigateway-any-method` as every verb it
/// stands for, and no security requirements.
fn path_item(item: &mut Map<String, Value>) {
    if let Some(any) = item.remove("x-amazon-apigateway-any-method") {
        for verb in VERBS {
            item.entry(verb).or_insert_with(|| any.clone());
        }
    }
    for operation in item.values_mut().filter_map(Value::as_object_mut) {
        operation.remove("security");
    }
}

/// The value without the AWS extensions.
fn stripped(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let aws = |k: &String| k.starts_with("x-amazon-apigateway");
            let kept = map.iter().filter(|(k, _)| !aws(k));
            Value::Object(kept.map(|(k, v)| (k.clone(), stripped(v))).collect())
        }
        Value::Array(items) => Value::Array(items.iter().map(stripped).collect()),
        other => other.clone(),
    }
}

/// The API's definition as the OASValidation step reads it.
pub fn document(doc: &Value) -> String {
    let mut doc = doc.clone();
    if let Some(paths) = doc.get_mut("paths").and_then(Value::as_object_mut) {
        let items = paths.values_mut().filter_map(Value::as_object_mut);
        items.for_each(path_item);
    }
    let mut doc = stripped(&doc);
    if let Some(map) = doc.as_object_mut() {
        map.remove("servers");
        map.remove("security");
        let found = match map.get("openapi") {
            Some(Value::String(found)) => found.clone(),
            other => other.map(Value::to_string).unwrap_or_default(),
        };
        let version = version(&found);
        map.insert("openapi".into(), Value::String(version));
    }
    if let Some(components) = doc.get_mut("components").and_then(Value::as_object_mut) {
        components.remove("securitySchemes");
    }
    serde_json::to_string_pretty(&doc).unwrap_or_default()
}
