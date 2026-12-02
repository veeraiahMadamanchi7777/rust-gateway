//! Built-in flow variables that are read straight from a message.

use crate::message::Message;
use crate::message_parts::{form_pairs, header, names, param};
use crate::value::Value;

/// Resolve the part of a variable name after `request.`, `response.` or
/// `message.` against a message.
pub fn message_variable(message: &Message, rest: &str) -> Option<Value> {
    if let Some(name) = rest.strip_prefix("header.") {
        let whole = message.headers.get(name).map(Value::from);
        return whole.or_else(|| header(message, name));
    }
    if let Some(name) = rest.strip_prefix("queryparam.") {
        let whole = message.query_param(name).map(Value::from);
        return whole.or_else(|| param(&message.query, name));
    }
    if let Some(name) = rest.strip_prefix("formparam.") {
        let pairs = form_pairs(message);
        let whole = pairs.iter().find(|(n, _)| n == name);
        return whole
            .map(|(_, v)| Value::from(v.as_str()))
            .or_else(|| param(&pairs, name));
    }
    collections(message, rest).or_else(|| whole_part(message, rest))
}

/// `headers.*`, `queryparams.*`, `formparams.*`.
fn collections(message: &Message, rest: &str) -> Option<Value> {
    if let Some(what) = rest.strip_prefix("headers.") {
        return names(message.headers.iter().map(|(n, _)| n), what);
    }
    if let Some(what) = rest.strip_prefix("queryparams.") {
        return names(message.query.iter().map(|(n, _)| n.as_str()), what);
    }
    let what = rest.strip_prefix("formparams.")?;
    let pairs = form_pairs(message);
    names(pairs.iter().map(|(n, _)| n.as_str()), what)
}

fn whole_part(message: &Message, rest: &str) -> Option<Value> {
    let text = |s: &str| (!s.is_empty()).then(|| Value::from(s));
    match rest {
        "verb" => text(&message.verb),
        "path" => text(&message.path),
        "uri" => text(&message.uri()),
        "content" => Some(Value::Str(message.content())),
        "status.code" => (message.status != 0).then_some(Value::Int(message.status as i64)),
        "reason.phrase" => text(&message.reason),
        _ => None,
    }
}
