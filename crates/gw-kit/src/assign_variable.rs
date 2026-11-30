use gw_core::{Message, MessageContext, Variables};

/// Write a flow variable so that message variables change the message:
/// `request.header.Authorization` sets the header itself, where a plain
/// `ctx.set` would only shadow it. Other names become custom variables.
pub fn assign_variable(ctx: &mut MessageContext, name: &str, value: &str) {
    let Some((prefix, rest)) = name.split_once('.') else {
        return ctx.set(name, value);
    };
    let in_response = ctx.in_response;
    let message = match prefix {
        "request" => &mut ctx.request,
        "response" => &mut ctx.response,
        "message" if in_response => &mut ctx.response,
        "message" => &mut ctx.request,
        _ => return ctx.set(name, value),
    };
    if !assign_to_message(message, rest, value) {
        ctx.set(name, value);
    }
}

/// True when `rest` named a part of the message that was then set.
fn assign_to_message(message: &mut Message, rest: &str, value: &str) -> bool {
    if let Some(header) = rest.strip_prefix("header.") {
        message.headers.set(header, value);
    } else if let Some(param) = rest.strip_prefix("queryparam.") {
        message.query.retain(|(name, _)| name != param);
        message.query.push((param.to_string(), value.to_string()));
    } else {
        match rest {
            "content" => message.body = value.as_bytes().to_vec(),
            "verb" => message.verb = value.to_string(),
            "path" => message.path = value.to_string(),
            "reason.phrase" => message.reason = value.to_string(),
            "status.code" => match value.parse() {
                Ok(status) => message.status = status,
                Err(_) => return false,
            },
            _ => return false,
        }
    }
    true
}

/// A flow variable as text; `None` when unset, null or empty.
pub fn variable_text(vars: &dyn Variables, name: &str) -> Option<String> {
    let value = vars.get(name)?;
    Some(value.to_string()).filter(|text| !text.is_empty())
}
