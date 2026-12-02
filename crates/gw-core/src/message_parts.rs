//! The multi-valued parts of a message as flow variables
//! (`reference/variables-reference`): a header's values split by commas,
//! repeated query and form parameters, indexed from 1, listed, counted;
//! and the names of all headers, query parameters and form parameters.

use crate::message::Message;
use crate::url_code::decode_pairs;
use crate::value::Value;

/// What follows a header, query or form parameter name.
enum Part {
    Index(usize),
    Values,
    Count,
    Text,
}

fn split_part(name: &str) -> Option<(&str, Part)> {
    for (suffix, part) in [
        (".values.count", Part::Count),
        (".values.string", Part::Text),
        (".values", Part::Values),
    ] {
        if let Some(base) = name.strip_suffix(suffix) {
            return Some((base, part));
        }
    }
    let (base, index) = name.rsplit_once('.')?;
    let index = index.parse::<usize>().ok().filter(|i| *i > 0)?;
    Some((base, Part::Index(index)))
}

/// A collection as Apigee prints one: `['hello', 'world']`.
fn collection(items: &[String]) -> Value {
    let quoted: Vec<String> = items.iter().map(|item| format!("'{item}'")).collect();
    Value::from(format!("[{}]", quoted.join(", ")))
}

fn answer(values: Vec<String>, part: Part, text: impl FnOnce() -> String) -> Option<Value> {
    match part {
        Part::Index(i) => values.get(i - 1).map(|v| Value::from(v.as_str())),
        Part::Count => Some(Value::Int(values.len() as i64)),
        _ if values.is_empty() => None,
        Part::Values => Some(collection(&values)),
        Part::Text => Some(Value::from(text())),
    }
}

/// `header.<name>.<N>`, `.values`, `.values.count`, `.values.string`.
pub fn header(message: &Message, name: &str) -> Option<Value> {
    let (base, part) = split_part(name)?;
    let lines = message.headers.get_all(base);
    let values: Vec<String> = lines
        .iter()
        .flat_map(|line| line.split(','))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect();
    answer(values, part, || lines.join(","))
}

/// `<kind>.<name>.<N>`, `.values`, `.values.count` over name/value pairs.
pub fn param(pairs: &[(String, String)], name: &str) -> Option<Value> {
    let (base, part) = split_part(name)?;
    let values: Vec<String> = pairs
        .iter()
        .filter(|(n, _)| n == base)
        .map(|(_, v)| v.clone())
        .collect();
    let joined = values.join(",");
    answer(values, part, || joined)
}

/// `count`, `names` and `names.string` of a list of names; a repeated
/// name is listed once, in the order first seen.
pub fn names<'a>(all: impl Iterator<Item = &'a str>, what: &str) -> Option<Value> {
    let mut seen: Vec<String> = Vec::new();
    for name in all {
        if !seen.iter().any(|s| s.eq_ignore_ascii_case(name)) {
            seen.push(name.to_string());
        }
    }
    match what {
        "count" => Some(Value::Int(seen.len() as i64)),
        "names" => Some(collection(&seen)),
        "names.string" => Some(Value::from(seen.join(","))),
        _ => None,
    }
}

/// The form parameters of a message body.
pub fn form_pairs(message: &Message) -> Vec<(String, String)> {
    decode_pairs(&message.content())
}
