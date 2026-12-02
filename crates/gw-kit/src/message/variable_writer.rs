use crate::{form, MessageRef};
use gw_core::{is_read_only, Message, MessageContext, ReadOnlyVariable, Value};

/// Which variable names reach into a message, and which parts they set.
/// The policies that write variables grew two sets of rules; each keeps
/// its own so that no policy changes behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageReach {
    /// `request`, `response` once it exists, `message` and any message a
    /// policy created; parts `header.*`, `queryparam.*`, `formparam.*`,
    /// `verb`, `path`, `uri`, `content`, `reason.phrase` and
    /// `status.code` (any number, truncated; anything else is dropped).
    /// AssignMessage's `<AssignVariable>` and JavaScript's `context`.
    AllMessages,
    /// `request`, `response` (even before the response flow), `message`;
    /// parts `header.*`, `queryparam.*`, `verb`, `path`, `content`,
    /// `reason.phrase` and a `status.code` that is a whole number from 0
    /// to 65535. Every other name, or a status code that is not one, is a
    /// plain variable. BasicAuthentication.
    FlowMessages,
}

/// Set a flow variable. Names that address part of a message
/// (`request.header.X`, `response.status.code`, `myMsg.content`, ...)
/// change the message itself, as `reach` allows; every other name is a
/// plain variable, where a plain `ctx.set` would only shadow the message.
/// A read-only variable (`gw_core::is_read_only`) is left as it is.
pub fn set_variable(ctx: &mut MessageContext, name: &str, value: Value, reach: MessageReach) {
    let _ = try_set_variable(ctx, name, value, reach);
}

/// `set_variable` that says when it refused a read-only variable.
pub fn try_set_variable(
    ctx: &mut MessageContext,
    name: &str,
    value: Value,
    reach: MessageReach,
) -> Result<(), ReadOnlyVariable> {
    refuse_read_only(name)?;
    if let Some((prefix, rest)) = name.split_once('.') {
        if is_message_part(rest, reach) {
            if let Some(message) = target(ctx, prefix, reach) {
                if write_part(message, rest, &value, reach) {
                    return Ok(());
                }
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

fn target<'a>(
    ctx: &'a mut MessageContext,
    prefix: &str,
    reach: MessageReach,
) -> Option<&'a mut Message> {
    match reach {
        MessageReach::AllMessages => {
            let target = MessageRef::parse(prefix);
            let named = matches!(target, MessageRef::Named(_));
            let known = !named || ctx.messages.contains_key(prefix);
            known.then(|| target.get_mut(ctx)).flatten()
        }
        MessageReach::FlowMessages => match prefix {
            "request" => Some(&mut ctx.request),
            "response" => Some(&mut ctx.response),
            "message" if ctx.in_response => Some(&mut ctx.response),
            "message" => Some(&mut ctx.request),
            _ => None,
        },
    }
}

fn is_message_part(rest: &str, reach: MessageReach) -> bool {
    const WHOLE: [&str; 5] = ["verb", "path", "content", "status.code", "reason.phrase"];
    const PREFIXES: [&str; 2] = ["header.", "queryparam."];
    let all = reach == MessageReach::AllMessages;
    WHOLE.contains(&rest)
        || PREFIXES.iter().any(|p| rest.starts_with(p))
        || (all && (rest == "uri" || rest.starts_with("formparam.")))
}

/// Write the part `rest` names; false when the value cannot go there.
fn write_part(message: &mut Message, rest: &str, value: &Value, reach: MessageReach) -> bool {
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
            _ => return write_status(message, &text, value, reach),
        }
    }
    true
}

fn write_status(message: &mut Message, text: &str, value: &Value, reach: MessageReach) -> bool {
    match reach {
        MessageReach::AllMessages => {
            if let Some(code) = value.as_f64() {
                message.status = code as u16;
            }
            true
        }
        MessageReach::FlowMessages => match text.parse() {
            Ok(status) => {
                message.status = status;
                true
            }
            Err(_) => false,
        },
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
