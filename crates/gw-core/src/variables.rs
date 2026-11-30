//! Built-in flow variables that are read straight from a message.

use crate::message::Message;
use crate::value::Value;

/// Resolve the part of a variable name after `request.`, `response.` or
/// `message.` against a message.
pub fn message_variable(message: &Message, rest: &str) -> Option<Value> {
    if let Some(name) = rest.strip_prefix("header.") {
        return message.headers.get(name).map(Value::from);
    }
    if let Some(name) = rest.strip_prefix("queryparam.") {
        return message.query_param(name).map(Value::from);
    }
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
