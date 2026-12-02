use crate::{form, MessageRef};
use gw_core::{is_read_only, Message, MessageContext, ReadOnlyVariable, Value};

/// Set a flow variable. A name that addresses part of a message changes
/// the message itself: `request`, `response` once it exists, `message` and
/// any message a policy created; parts `header.*`, `queryparam.*`,
/// `formparam.*`, `verb`, `path`, `uri`, `content`, `reason.phrase` and
/// `status.code` (a number, truncated; anything else is dropped). Every
/// other name is a plain variable, where a plain `ctx.set` would only
/// shadow the message. A read-only variable (`gw_core::is_read_only`) is
/// left as it is. Every policy that writes a variable a bundle names uses
/// this one rule.
pub fn set_variable(ctx: &mut MessageContext, name: &str, value: Value) {
    let _ = try_set_variable(ctx, name, value);
}

/// `set_variable` that says when it refused a read-only variable.
pub fn try_set_variable(
    ctx: &mut MessageContext,
    name: &str,
    value: Value,
) -> Result<(), ReadOnlyVariable> {
    refuse_read_only(name)?;
    if let Some((prefix, rest)) = name.split_once('.') {
        if is_message_part(rest) {
            if let Some(message) = target(ctx, prefix) {
                write_part(message, rest, &value);
                return Ok(());
            }
        }
    }
    ctx.set(name, value);
    Ok(())
}

/// Remove a flow variable a bundle names; a read-only one is refused.
pub fn remove_variable(ctx: &mut MessageContext, name: &str) -> Result<(), ReadOnlyVariable> {
    refuse_read_only(name)?;
    ctx.remove(name);
    Ok(())
}

fn refuse_read_only(name: &str) -> Result<(), ReadOnlyVariable> {
    match is_read_only(name) {
        true => Err(ReadOnlyVariable(name.to_string())),
        false => Ok(()),
    }
}

fn target<'a>(ctx: &'a mut MessageContext, prefix: &str) -> Option<&'a mut Message> {
    let target = MessageRef::parse(prefix);
    let named = matches!(target, MessageRef::Named(_));
    let known = !named || ctx.messages.contains_key(prefix);
    known.then(|| target.get_mut(ctx)).flatten()
}

fn is_message_part(rest: &str) -> bool {
    const WHOLE: [&str; 6] = [
        "verb",
        "path",
        "uri",
        "content",
        "status.code",
        "reason.phrase",
    ];
    const PREFIXES: [&str; 3] = ["header.", "queryparam.", "formparam."];
    WHOLE.contains(&rest) || PREFIXES.iter().any(|p| rest.starts_with(p))
}

/// Write the part `rest` names.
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
        match rest {
            "verb" => message.verb = text,
            "path" | "uri" => message.path = text,
            "content" => message.body = text.into_bytes(),
            "reason.phrase" => message.reason = text,
            _ => write_status(message, value),
        }
    }
}

fn write_status(message: &mut Message, value: &Value) {
    if let Some(code) = value.as_f64() {
        message.status = code as u16;
    }
}

/// Replace every pair called `name` with one pair.
pub(crate) fn set_pair(pairs: &mut Vec<(String, String)>, name: &str, value: &str) {
    pairs.retain(|(n, _)| n != name);
    pairs.push((name.to_string(), value.to_string()));
}

/// A flow variable as text; `None` when unset, null or empty.
pub fn variable_text(vars: &dyn gw_core::Variables, name: &str) -> Option<String> {
    let value = vars.get(name)?;
    Some(value.to_string()).filter(|text| !text.is_empty())
}
