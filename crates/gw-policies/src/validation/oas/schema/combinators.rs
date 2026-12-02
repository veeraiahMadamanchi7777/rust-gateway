//! `allOf` (ignored when `additionalProperties` is false, as Apigee's page
//! says), `anyOf`, `oneOf`, `not`, and the `discriminator` object
//! (`propertyName`, `mapping`) choosing the one schema of `oneOf` or
//! `anyOf` to apply.

use super::At;
use serde_json::Value;

pub fn check(at: &At, schema: &Value, value: &Value) -> Result<(), String> {
    let list = |key: &str| schema.get(key).and_then(Value::as_array);
    let closed = schema.get("additionalProperties") == Some(&Value::Bool(false));
    if let Some(all) = list("allOf").filter(|_| !closed) {
        all.iter()
            .try_for_each(|part| at.nested().check(part, value))?;
    }
    if let Some(discriminator) = schema.get("discriminator") {
        if list("oneOf").or(list("anyOf")).is_some() {
            return discriminated(at, discriminator, value);
        }
    }
    if let Some(any) = list("anyOf") {
        if !any
            .iter()
            .any(|part| at.nested().check(part, value).is_ok())
        {
            return at.fail("Instance failed to match at least one required schema among anyOf");
        }
    }
    if let Some(one) = list("oneOf") {
        let matched = one
            .iter()
            .filter(|part| at.nested().check(part, value).is_ok())
            .count();
        if matched != 1 {
            return at.fail(format!(
                "Instance failed to match exactly one schema (matched {matched} out of {})",
                one.len()
            ));
        }
    }
    match schema.get("not") {
        Some(not) if at.nested().check(not, value).is_ok() => {
            at.fail("Instance matched a schema which it should not have")
        }
        _ => Ok(()),
    }
}

/// The schema the discriminator names for this value: its `mapping` entry,
/// or the schema of that name under `components/schemas`.
fn discriminated(at: &At, discriminator: &Value, value: &Value) -> Result<(), String> {
    let property = discriminator.get("propertyName").and_then(Value::as_str);
    let property = property.unwrap_or_default();
    let Some(name) = value.get(property).and_then(Value::as_str) else {
        return at.fail(format!(
            "Discriminator property '{property}' is missing or not a string"
        ));
    };
    let mapped = discriminator.get("mapping").and_then(|m| m.get(name));
    let reference = match mapped.and_then(Value::as_str) {
        Some(target) if target.starts_with('#') => target.to_string(),
        Some(target) => format!("#/components/schemas/{target}"),
        None => format!("#/components/schemas/{name}"),
    };
    let Some(target) = super::super::spec::pointer::resolve(&at.spec().doc, &reference) else {
        return at.fail(format!(
            "Discriminator value '{name}' does not name a schema"
        ));
    };
    at.nested().check(target, value)
}
