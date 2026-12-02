//! `$ref` within the document: a JSON pointer after `#`.

use serde_json::Value;

/// The most `$ref` hops followed in a row, so a reference cycle that never
/// reaches a schema cannot loop.
const MAX_HOPS: usize = 32;

/// The value a local reference (`#/components/schemas/Pet`) points at.
pub fn resolve<'a>(doc: &'a Value, reference: &str) -> Option<&'a Value> {
    let pointer = reference.strip_prefix('#')?;
    if pointer.is_empty() {
        return Some(doc);
    }
    let decoded = super::percent_decode(pointer);
    let mut node = doc;
    for token in decoded.strip_prefix('/')?.split('/') {
        let token = token.replace("~1", "/").replace("~0", "~");
        node = match node {
            Value::Object(map) => map.get(&token)?,
            Value::Array(items) => items.get(token.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(node)
}

/// Follow `$ref` until a value that is not a reference.
pub fn deref<'a>(doc: &'a Value, mut value: &'a Value) -> &'a Value {
    for _ in 0..MAX_HOPS {
        match value.get("$ref").and_then(Value::as_str) {
            Some(reference) => match resolve(doc, reference) {
                Some(target) => value = target,
                None => return value,
            },
            None => return value,
        }
    }
    value
}
