use crate::{form, MessageRef};
use gw_core::{Message, MessageContext, Value};

/// Set a flow variable. Names that address part of a message
/// (`request.header.X`, `response.status.code`, `myMsg.content`, ...)
/// change the message itself; every other name is a plain variable.
pub fn set_variable(ctx: &mut MessageContext, name: &str, value: Value) {
    if let Some((prefix, rest)) = name.split_once('.') {
        let target = MessageRef::parse(prefix);
        let known = !matches!(target, MessageRef::Named(_)) || ctx.messages.contains_key(prefix);
        if known && is_message_part(rest) {
            if let Some(message) = target.get_mut(ctx) {
                write_part(message, rest, &value);
                return;
            }
        }
    }
    ctx.set(name, value);
}

fn is_message_part(rest: &str) -> bool {
    const WHOLE: [&str; 6] = [
        "verb",
        "path",
        "content",
        "status.code",
        "reason.phrase",
        "uri",
    ];
    const PREFIXES: [&str; 3] = ["header.", "queryparam.", "formparam."];
    WHOLE.contains(&rest) || PREFIXES.iter().any(|p| rest.starts_with(p))
}

fn write_part(message: &mut Message, rest: &str, value: &Value) {
    let text = value.to_string();
    if let Some(header) = rest.strip_prefix("header.") {
        message.headers.set(header, &text);
    } else if let Some(param) = rest.strip_prefix("queryparam.") {
        set_pair(&mut message.query, param, &text);
    } else if let Some(param) = rest.strip_prefix("formparam.") {
        let mut pairs = form::read(message);
        set_pair(&mut pairs, param, &text);
        form::write(message, &pairs);
    } else {
        write_field(message, rest, text, value);
    }
}

fn write_field(message: &mut Message, rest: &str, text: String, value: &Value) {
    match rest {
        "verb" => message.verb = text,
        "path" | "uri" => message.path = text,
        "content" => message.body = text.into_bytes(),
        "reason.phrase" => message.reason = text,
        _ => {
            if let Some(code) = value.as_f64() {
                message.status = code as u16;
            }
        }
    }
}

/// Replace every pair called `name` with one pair.
pub(crate) fn set_pair(pairs: &mut Vec<(String, String)>, name: &str, value: &str) {
    pairs.retain(|(n, _)| n != name);
    pairs.push((name.to_string(), value.to_string()));
}
