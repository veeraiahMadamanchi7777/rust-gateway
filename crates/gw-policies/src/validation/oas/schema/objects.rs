//! `required`, `properties`, `additionalProperties` (the boolean form only,
//! as Apigee's page says), `minProperties`, `maxProperties`.

use super::At;
use serde_json::{Map, Value};

pub fn check(at: &At, schema: &Value, value: &Value) -> Result<(), String> {
    let Some(object) = value.as_object() else {
        return Ok(());
    };
    counts(at, schema, object)?;
    let required = schema.get("required").and_then(Value::as_array);
    let names = required.into_iter().flatten().filter_map(Value::as_str);
    let missing: Vec<&str> = names.filter(|name| !object.contains_key(*name)).collect();
    if !missing.is_empty() {
        return at.fail(format!(
            "Object has missing required properties ([\"{}\"])",
            missing.join("\",\"")
        ));
    }
    let properties = schema.get("properties").and_then(Value::as_object);
    if schema.get("additionalProperties") == Some(&Value::Bool(false)) {
        let known = |name: &String| properties.is_some_and(|p| p.contains_key(name));
        let extra: Vec<&str> = object
            .keys()
            .filter(|n| !known(n))
            .map(String::as_str)
            .collect();
        if !extra.is_empty() {
            return at.fail(format!(
                "Object instance has properties which are not allowed by the schema: [\"{}\"]",
                extra.join("\",\"")
            ));
        }
    }
    let Some(properties) = properties else {
        return Ok(());
    };
    object
        .iter()
        .try_for_each(|(name, item)| match properties.get(name) {
            Some(item_schema) => at.child(name).check(item_schema, item),
            None => Ok(()),
        })
}

fn counts(at: &At, schema: &Value, object: &Map<String, Value>) -> Result<(), String> {
    let count = object.len() as u64;
    let limit = |key: &str| schema.get(key).and_then(Value::as_u64);
    if let Some(min) = limit("minProperties").filter(|min| count < *min) {
        return at.fail(format!(
            "Object has too few properties (found {count} but schema requires at least {min})"
        ));
    }
    if let Some(max) = limit("maxProperties").filter(|max| count > *max) {
        return at.fail(format!(
            "Object has too many properties (found {count} but schema requires at most {max})"
        ));
    }
    Ok(())
}
