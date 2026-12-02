//! A parameter's text read as the JSON value its schema describes, by its
//! serialization style (OpenAPI 3.0, "Style Values"): `form`, `simple`,
//! `label`, `matrix`, `spaceDelimited`, `pipeDelimited`, `deepObject`.
//! Text that is not of the schema's type stays a string, so the schema
//! check reports the mismatch.

use super::super::super::spec::Spec;
use serde_json::{Map, Number, Value};

pub fn value(spec: &Spec, schema: &Value, raw: &[String], style: &str, explode: bool) -> Value {
    let schema = spec.deref(schema);
    match schema.get("type").and_then(Value::as_str) {
        Some("array") => {
            let items = schema.get("items").map(|s| spec.deref(s));
            let parts = split(raw, style, explode);
            Value::Array(parts.iter().map(|part| scalar(items, part)).collect())
        }
        Some("object") => object(spec, schema, raw, style, explode),
        _ => scalar(Some(schema), raw.first().map_or("", String::as_str)),
    }
}

/// The items of an array parameter: repeated parameters, or one value cut
/// at the style's delimiter.
fn split(raw: &[String], style: &str, explode: bool) -> Vec<String> {
    if raw.len() > 1 || (style == "form" && explode) {
        return raw.to_vec();
    }
    let delimiter = match style {
        "spaceDelimited" => ' ',
        "pipeDelimited" => '|',
        "label" if explode => '.',
        _ => ',',
    };
    let first = raw.first().map_or("", String::as_str);
    first.split(delimiter).map(str::to_string).collect()
}

/// An object parameter: `deepObject` pairs (kept as strings, the only
/// values Apigee's page says it supports), or `k,v,k,v` / `k=v,k=v`.
fn object(spec: &Spec, schema: &Value, raw: &[String], style: &str, explode: bool) -> Value {
    let pairs: Vec<(String, String)> = if style == "deepObject" || explode {
        let joined = raw.join(",");
        let entries = if style == "deepObject" {
            raw.to_vec()
        } else {
            split(&[joined], style, false)
        };
        let pair = |e: &String| {
            e.split_once('=')
                .map(|(k, v)| (k.to_string(), v.to_string()))
        };
        entries.iter().filter_map(pair).collect()
    } else {
        let parts = split(raw, style, false);
        parts
            .chunks(2)
            .map(|c| (c[0].clone(), c.get(1).cloned().unwrap_or_default()))
            .collect()
    };
    let mut map = Map::new();
    for (key, text) in pairs {
        let property = schema
            .get("properties")
            .and_then(|p| p.get(&key))
            .map(|s| spec.deref(s));
        let value = match style {
            "deepObject" => Value::String(text),
            _ => scalar(property, &text),
        };
        map.insert(key, value);
    }
    Value::Object(map)
}

fn scalar(schema: Option<&Value>, text: &str) -> Value {
    let kind = schema.and_then(|s| s.get("type")).and_then(Value::as_str);
    let parsed = match kind {
        Some("integer") => text
            .parse::<i64>()
            .ok()
            .map(Number::from)
            .map(Value::Number),
        Some("number") => number(text),
        Some("boolean") => match text {
            "true" => Some(Value::Bool(true)),
            "false" => Some(Value::Bool(false)),
            _ => None,
        },
        _ => None,
    };
    parsed.unwrap_or_else(|| Value::String(text.to_string()))
}

fn number(text: &str) -> Option<Value> {
    if let Ok(whole) = text.parse::<i64>() {
        return Some(Value::Number(whole.into()));
    }
    let float = text.parse::<f64>().ok()?;
    Number::from_f64(float).map(Value::Number)
}
