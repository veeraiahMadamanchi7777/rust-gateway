//! `items`, `minItems`, `maxItems`, `uniqueItems`.

use super::scalars::same;
use super::At;
use serde_json::Value;

pub fn check(at: &At, schema: &Value, value: &Value) -> Result<(), String> {
    let Some(items) = value.as_array() else {
        return Ok(());
    };
    let count = items.len() as u64;
    let limit = |key: &str| schema.get(key).and_then(Value::as_u64);
    if let Some(min) = limit("minItems").filter(|min| count < *min) {
        return at.fail(format!(
            "Array is too short: must have at least {min} elements but instance has {count} elements"
        ));
    }
    if let Some(max) = limit("maxItems").filter(|max| count > *max) {
        return at.fail(format!(
            "Array is too long: must have at most {max} elements but instance has {count} elements"
        ));
    }
    let unique = schema.get("uniqueItems").and_then(Value::as_bool) == Some(true);
    if unique && has_duplicates(items) {
        return at.fail("Array must not contain duplicate elements");
    }
    match schema.get("items") {
        Some(item_schema) => items
            .iter()
            .enumerate()
            .try_for_each(|(i, item)| at.child(&i.to_string()).check(item_schema, item)),
        None => Ok(()),
    }
}

fn has_duplicates(items: &[Value]) -> bool {
    items
        .iter()
        .enumerate()
        .any(|(i, a)| items[i + 1..].iter().any(|b| same(a, b)))
}
