//! A Swagger 2.0 definition (`get-export --export-type swagger`, and most
//! SAM `DefinitionBody`s) as the OpenAPI 3.0 document the rest of the kit
//! reads: `host`, `basePath` and `schemes` become `servers`,
//! `securityDefinitions` and `definitions` move under `components`, body
//! and form parameters become a `requestBody`, parameter and response
//! types become schemas. The `x-amazon-apigateway-*` extensions are the
//! same in both and are kept where they are.

use super::swagger_params::{headers, parameters};
use serde_json::{json, Map, Value};

/// The media types of an operation, or of the document, or JSON.
fn media(op: &Value, doc: &Value, key: &str) -> Vec<String> {
    let listed = op[key].as_array().or_else(|| doc[key].as_array());
    let found = listed.into_iter().flatten().filter_map(Value::as_str);
    let found: Vec<String> = found.map(str::to_string).collect();
    match found.is_empty() {
        true => vec!["application/json".into()],
        false => found,
    }
}

/// `{type: x}` under each media type.
pub fn content(types: &[String], schema: &Value) -> Value {
    let each = types
        .iter()
        .map(|t| (t.clone(), json!({ "schema": schema })));
    Value::Object(each.collect())
}

fn response(value: &Value, types: &[String]) -> Value {
    let mut out = value.as_object().cloned().unwrap_or_default();
    if let Some(schema) = out.remove("schema") {
        out.insert("content".into(), content(types, &schema));
    }
    if let Some(found) = out.remove("headers") {
        out.insert("headers".into(), headers(&found));
    }
    out.remove("examples");
    out.entry("description").or_insert(json!(""));
    Value::Object(out)
}

fn responses(value: &Value, types: &[String]) -> Value {
    let all = value.as_object().into_iter().flatten();
    let each = all.map(|(code, r)| (code.clone(), response(r, types)));
    Value::Object(each.collect())
}

fn operation(op: &Value, doc: &Value) -> Value {
    let mut out = op.as_object().cloned().unwrap_or_default();
    let (consumes, produces) = (media(op, doc, "consumes"), media(op, doc, "produces"));
    for key in ["consumes", "produces", "schemes"] {
        out.remove(key);
    }
    if let Some(found) = out.remove("parameters") {
        let (params, body) = parameters(&found, &consumes);
        out.insert("parameters".into(), params);
        if let Some(body) = body {
            out.insert("requestBody".into(), body);
        }
    }
    if let Some(found) = out.remove("responses") {
        out.insert("responses".into(), responses(&found, &produces));
    }
    Value::Object(out)
}

const VERBS: [&str; 9] = [
    "get",
    "put",
    "post",
    "delete",
    "options",
    "head",
    "patch",
    "trace",
    "x-amazon-apigateway-any-method",
];

fn path_item(item: &Value, doc: &Value) -> Value {
    let Some(map) = item.as_object() else {
        return item.clone();
    };
    let convert = |(key, value): (&String, &Value)| {
        let value = match key.as_str() {
            "parameters" => parameters(value, &[]).0,
            verb if VERBS.contains(&verb) => operation(value, doc),
            _ => value.clone(),
        };
        (key.clone(), value)
    };
    Value::Object(map.iter().map(convert).collect())
}

/// `servers` from `schemes`, `host` and `basePath`.
fn servers(doc: &Value) -> Value {
    let scheme = doc["schemes"][0].as_str().unwrap_or("https");
    let base = doc["basePath"].as_str().unwrap_or("/");
    let url = match doc["host"].as_str() {
        Some(host) => format!("{scheme}://{host}{base}"),
        None => base.to_string(),
    };
    json!([{ "url": url }])
}

fn components(doc: &Value) -> Value {
    let mut out = Map::new();
    let moved = [
        ("definitions", "schemas"),
        ("securityDefinitions", "securitySchemes"),
    ];
    for (from, to) in moved {
        if let Some(found) = doc.get(from) {
            out.insert(to.into(), found.clone());
        }
    }
    if let Some(found) = doc.get("responses") {
        out.insert(
            "responses".into(),
            responses(found, &media(doc, doc, "produces")),
        );
    }
    if let Some(found) = doc.get("parameters").and_then(Value::as_object) {
        let one =
            |(k, v): (&String, &Value)| (k.clone(), parameters(&json!([v]), &[]).0[0].clone());
        out.insert(
            "parameters".into(),
            Value::Object(found.iter().map(one).collect()),
        );
    }
    Value::Object(out)
}

const MOVED: [&str; 9] = [
    "swagger",
    "host",
    "basePath",
    "schemes",
    "consumes",
    "produces",
    "definitions",
    "securityDefinitions",
    "parameters",
];

/// The OpenAPI 3.0 form of a Swagger 2.0 document.
pub fn to_openapi(doc: &Value) -> Value {
    let mut out = Map::new();
    out.insert("openapi".into(), json!("3.0.1"));
    for (key, value) in doc.as_object().into_iter().flatten() {
        let value = match key.as_str() {
            k if MOVED.contains(&k) || k == "responses" => continue,
            "paths" => {
                let all = value.as_object().into_iter().flatten();
                Value::Object(all.map(|(p, i)| (p.clone(), path_item(i, doc))).collect())
            }
            _ => value.clone(),
        };
        out.insert(key.clone(), value);
    }
    out.insert("servers".into(), servers(doc));
    out.insert("components".into(), components(doc));
    let mut converted = Value::Object(out);
    references(&mut converted);
    converted
}

/// `#/definitions/x` and the like, as OpenAPI 3.0 names them.
fn references(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map.iter_mut() {
                match (key.as_str(), inner.as_str()) {
                    ("$ref", Some(target)) => *inner = json!(moved(target)),
                    _ => references(inner),
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(references),
        _ => {}
    }
}

fn moved(target: &str) -> String {
    let pairs = [
        ("#/definitions/", "#/components/schemas/"),
        ("#/parameters/", "#/components/parameters/"),
        ("#/responses/", "#/components/responses/"),
    ];
    let found = pairs.iter().find(|(from, _)| target.starts_with(from));
    match found {
        Some((from, to)) => format!("{to}{}", &target[from.len()..]),
        None => target.to_string(),
    }
}
