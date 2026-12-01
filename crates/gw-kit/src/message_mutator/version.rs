//! The HTTP version of a message, as the `<message>.version` flow
//! variable (`request.version`, `MyCustomRequest.version`). `<Set>` and
//! `<Copy>` write it; the version the gateway speaks to a backend does not
//! change with it.

use crate::MessageRef;
use gw_core::{MessageContext, Value, Variables};

fn variable(ctx: &MessageContext, message: &MessageRef) -> String {
    let name = match message {
        MessageRef::Message if ctx.in_response => "response",
        MessageRef::Message => "request",
        other => other.name(),
    };
    format!("{name}.version")
}

pub fn read_version(ctx: &MessageContext, message: &MessageRef) -> Option<String> {
    let value = ctx.get(&variable(ctx, message))?;
    Some(value.to_string()).filter(|v| !v.is_empty())
}

pub fn write_version(ctx: &mut MessageContext, message: &MessageRef, version: &str) {
    let name = variable(ctx, message);
    ctx.set(&name, Value::from(version));
}
