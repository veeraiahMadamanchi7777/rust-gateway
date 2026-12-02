//! `minLength`, `maxLength` (in characters), `pattern` and `format`.

use super::{formats, At};
use serde_json::Value;

pub fn check(at: &At, schema: &Value, value: &Value) -> Result<(), String> {
    if let Some(format) = schema.get("format").and_then(Value::as_str) {
        if !formats::conforms(format, value) {
            return at.fail(format!("Value {value} is not a valid {format}"));
        }
    }
    let Some(text) = value.as_str() else {
        return Ok(());
    };
    let length = text.chars().count() as u64;
    let limit = |key: &str| schema.get(key).and_then(Value::as_u64);
    if let Some(min) = limit("minLength").filter(|min| length < *min) {
        return at.fail(format!(
            "String \"{text}\" is too short (length: {length}, required minimum: {min})"
        ));
    }
    if let Some(max) = limit("maxLength").filter(|max| length > *max) {
        return at.fail(format!(
            "String \"{text}\" is too long (length: {length}, maximum allowed: {max})"
        ));
    }
    if let Some(pattern) = schema.get("pattern").and_then(Value::as_str) {
        let matched = at.spec().patterns.matches(pattern, text);
        match matched {
            Ok(true) => {}
            Ok(false) => {
                return at.fail(format!(
                    "ECMA 262 regex \"{pattern}\" does not match input string \"{text}\""
                ))
            }
            Err(reason) => return at.fail(reason),
        }
    }
    Ok(())
}
