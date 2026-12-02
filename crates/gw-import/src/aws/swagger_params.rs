//! Swagger 2.0 parameters and headers in their OpenAPI 3.0 form: the type
//! keywords of a path, query or header parameter go into its `schema`; a
//! `body` parameter, or the `formData` ones, become the `requestBody`.

use super::swagger::content;
use serde_json::{json, Map, Value};

/// The keywords that describe a value's type, which OpenAPI 3.0 keeps in
/// a schema.
const TYPED: [&str; 16] = [
    "type",
    "format",
    "items",
    "enum",
    "default",
    "maximum",
    "minimum",
    "exclusiveMaximum",
    "exclusiveMinimum",
    "maxLength",
    "minLength",
    "pattern",
    "maxItems",
    "minItems",
    "uniqueItems",
    "multipleOf",
];

/// A value with its type keywords moved into `schema`.
fn typed(value: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    let mut schema = Map::new();
    for (key, inner) in value.as_object().into_iter().flatten() {
        match key.as_str() {
            "collectionFormat" => {}
            "allowEmptyValue" => {
                out.insert(key.clone(), inner.clone());
            }
            k if TYPED.contains(&k) => {
                schema.insert(key.clone(), inner.clone());
            }
            _ => {
                out.insert(key.clone(), inner.clone());
            }
        }
    }
    if !schema.is_empty() {
        out.insert("schema".into(), Value::Object(schema));
    }
    out
}

/// Response headers: `{X: {type: string}}` to `{X: {schema: {type: string}}}`.
pub fn headers(value: &Value) -> Value {
    let all = value.as_object().into_iter().flatten();
    let each = all.map(|(name, h)| (name.clone(), Value::Object(typed(h))));
    Value::Object(each.collect())
}

/// The `formData` parameters as one object schema.
fn form(fields: &[&Value], consumes: &[String]) -> Value {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for field in fields {
        let name = field["name"].as_str().unwrap_or_default().to_string();
        if field["required"] == true {
            required.push(json!(name));
        }
        let schema = typed(field).remove("schema").unwrap_or(json!({}));
        properties.insert(name, schema);
    }
    let multipart = consumes.iter().any(|c| c == "multipart/form-data");
    let kind = match multipart {
        true => "multipart/form-data",
        false => "application/x-www-form-urlencoded",
    };
    let mut schema = json!({"type": "object", "properties": properties});
    let mut body = json!({});
    if !required.is_empty() {
        schema["required"] = json!(required);
        body["required"] = json!(true);
    }
    body["content"] = content(&[kind.to_string()], &schema);
    body
}

/// A `body` parameter as a request body.
fn body(param: &Value, consumes: &[String]) -> Value {
    let schema = param.get("schema").cloned().unwrap_or(json!({}));
    let mut out = json!({ "content": content(consumes, &schema) });
    for key in ["description", "required"] {
        if let Some(found) = param.get(key) {
            out[key] = found.clone();
        }
    }
    out
}

/// The parameters (a list) and the request body they hold, if any.
pub fn parameters(value: &Value, consumes: &[String]) -> (Value, Option<Value>) {
    let all: Vec<&Value> = value.as_array().into_iter().flatten().collect();
    let place = |p: &&Value| p["in"].as_str().unwrap_or_default().to_string();
    let forms: Vec<&Value> = all
        .iter()
        .copied()
        .filter(|p| place(p) == "formData")
        .collect();
    let mut request = match forms.is_empty() {
        true => None,
        false => Some(form(&forms, consumes)),
    };
    let mut kept = Vec::new();
    for param in all {
        match place(&param).as_str() {
            "formData" => {}
            "body" => request = Some(body(param, consumes)),
            _ => kept.push(Value::Object(typed(param))),
        }
    }
    (Value::Array(kept), request)
}
