//! `type` (with `nullable`), `enum`, and the numeric keywords `minimum`,
//! `maximum`, `exclusiveMinimum`, `exclusiveMaximum` (booleans in OpenAPI
//! 3.0) and `multipleOf`.

use super::At;
use serde_json::Value;

pub fn check(at: &At, schema: &Value, value: &Value) -> Result<(), String> {
    if let Some(wanted) = schema.get("type").and_then(Value::as_str) {
        let actual = type_name(value);
        let fits = actual == wanted || (wanted == "number" && actual == "integer");
        if !fits {
            let reason = format!(
                "Instance type ({actual}) does not match any allowed primitive type (allowed: [\"{wanted}\"])"
            );
            return at.fail(reason);
        }
    }
    if let Some(allowed) = schema.get("enum").and_then(Value::as_array) {
        if !allowed.iter().any(|option| same(option, value)) {
            let options = Value::Array(allowed.clone());
            return at.fail(format!(
                "Instance value ({value}) not found in enum (possible values: {options})"
            ));
        }
    }
    match value.as_f64() {
        Some(number) => numeric(at, schema, number),
        None => Ok(()),
    }
}

/// The JSON Schema type of a value; a number without a fraction is an
/// integer.
pub fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(n) if n.is_i64() || n.is_u64() => "integer",
        Value::Number(n) if n.as_f64().is_some_and(|f| f.fract() == 0.0) => "integer",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// Equal as JSON values, with numbers compared by value (`1` and `1.0`).
pub fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) if a.is_number() && b.is_number() => x == y,
        _ => a == b,
    }
}

fn numeric(at: &At, schema: &Value, number: f64) -> Result<(), String> {
    let flag = |key: &str| schema.get(key).and_then(Value::as_bool) == Some(true);
    if let Some(minimum) = schema.get("minimum").and_then(Value::as_f64) {
        let exclusive = flag("exclusiveMinimum");
        if number < minimum || (exclusive && number == minimum) {
            let rule = if exclusive {
                "greater than"
            } else {
                "at least"
            };
            return at.fail(format!(
                "Numeric instance {number} must be {rule} {minimum}"
            ));
        }
    }
    if let Some(maximum) = schema.get("maximum").and_then(Value::as_f64) {
        let exclusive = flag("exclusiveMaximum");
        if number > maximum || (exclusive && number == maximum) {
            let rule = if exclusive { "less than" } else { "at most" };
            return at.fail(format!(
                "Numeric instance {number} must be {rule} {maximum}"
            ));
        }
    }
    if let Some(divisor) = schema.get("multipleOf").and_then(Value::as_f64) {
        let quotient = number / divisor;
        if divisor > 0.0 && (quotient - quotient.round()).abs() > 1e-9 {
            return at.fail(format!(
                "Numeric instance {number} is not a multiple of {divisor}"
            ));
        }
    }
    Ok(())
}
