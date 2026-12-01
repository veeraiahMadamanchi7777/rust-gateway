//! The string functions of the XPath 1.0 core library.

use super::eval::Context;
use super::value::Value;

pub fn string_function<'a, 'i>(
    name: &str,
    values: &[Value<'a, 'i>],
    ctx: &Context<'a, 'i>,
) -> Option<Value<'a, 'i>> {
    // An absent first argument is the context node's string-value.
    let arg = |index: usize| match values.get(index) {
        Some(value) => value.text(),
        None => ctx.node.string_value(),
    };
    let (a, b) = (arg(0), values.get(1).map(Value::text).unwrap_or_default());
    Some(match name {
        "string" => Value::Text(a),
        "concat" => Value::Text(values.iter().map(Value::text).collect()),
        "starts-with" => Value::Boolean(a.starts_with(&b)),
        "contains" => Value::Boolean(a.contains(&b)),
        "substring-before" => Value::Text(a.split_once(&b).map_or("", |(before, _)| before).into()),
        "substring-after" => Value::Text(a.split_once(&b).map_or("", |(_, after)| after).into()),
        "substring" => Value::Text(substring(&a, values)),
        "string-length" => Value::Number(a.chars().count() as f64),
        "normalize-space" => Value::Text(a.split_whitespace().collect::<Vec<_>>().join(" ")),
        "translate" => Value::Text(translate(&a, &b, &values[2].text())),
        _ => return None,
    })
}

/// `substring(text, start, length?)`: positions count from 1 and the
/// bounds are rounded, as the specification defines it.
fn substring(text: &str, values: &[Value]) -> String {
    let round = |value: &Value| (value.number() + 0.5).floor();
    let start = values.get(1).map_or(f64::NAN, round);
    let end = values.get(2).map(|length| start + round(length));
    let inside = |position: f64| position >= start && end.is_none_or(|end| position < end);
    let chars = text.chars().enumerate();
    chars
        .filter(|(index, _)| inside((index + 1) as f64))
        .map(|(_, c)| c)
        .collect()
}

/// Replace each character found in `from` by the one at the same place
/// in `to`, or drop it when `to` is shorter.
fn translate(text: &str, from: &str, to: &str) -> String {
    let to: Vec<char> = to.chars().collect();
    let mapped = |c: char| match from.chars().position(|f| f == c) {
        Some(index) => to.get(index).copied(),
        None => Some(c),
    };
    text.chars().filter_map(mapped).collect()
}
