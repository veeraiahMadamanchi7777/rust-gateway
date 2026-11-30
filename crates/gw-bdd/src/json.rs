//! Reading one value out of a JSON document by a dotted path such as
//! `fault.detail.errorcode` or `credentials[0].consumerKey` (a leading
//! `$.` is allowed).

use serde_json::Value;

fn step<'a>(value: &'a Value, segment: &str) -> &'a Value {
    let (name, indexes) = segment.split_once('[').unwrap_or((segment, ""));
    let mut found = if name.is_empty() { value } else { &value[name] };
    for index in indexes.split('[').filter(|i| !i.is_empty()) {
        let index: usize = index.trim_end_matches(']').parse().expect("an array index");
        found = &found[index];
    }
    found
}

/// The value at `path`, or `Value::Null` when nothing is there.
pub fn at<'a>(document: &'a Value, path: &str) -> &'a Value {
    let path = path.trim_start_matches('$').trim_start_matches('.');
    let segments = path.split('.').filter(|s| !s.is_empty());
    segments.fold(document, step)
}

/// How a value is written in a feature file: a string without its quotes,
/// anything else as JSON (`3`, `true`, `null`, `["a"]`).
pub fn shown(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}
