//! Builds the outbound request for a target call.

use gw_core::{Message, MessageContext, Value, Variables};

fn enabled(ctx: &MessageContext, variable: &str) -> bool {
    match ctx.get(variable) {
        Some(Value::Bool(b)) => b,
        Some(other) => !other.to_string().eq_ignore_ascii_case("false"),
        None => true,
    }
}

/// What follows the target's own URL: the proxy path suffix and the query
/// string, unless `target.copy.pathsuffix` or `target.copy.queryparams`
/// is false.
pub fn tail(ctx: &MessageContext) -> String {
    let mut tail = String::new();
    if enabled(ctx, "target.copy.pathsuffix") {
        if let Some(suffix) = ctx.get("proxy.pathsuffix") {
            tail.push_str(&suffix.to_string());
        }
    }
    if enabled(ctx, "target.copy.queryparams") && !ctx.request.query.is_empty() {
        let pairs: Vec<String> = ctx.request.query.iter().map(pair).collect();
        tail.push('?');
        tail.push_str(&pairs.join("&"));
    }
    tail
}

fn pair((name, value): &(String, String)) -> String {
    if value.is_empty() {
        name.clone()
    } else {
        format!("{name}={value}")
    }
}

/// Join a base URL and a tail without doubling or dropping the slash.
pub fn join(base: &str, tail: &str) -> String {
    if tail.is_empty() || tail.starts_with('?') {
        return format!("{base}{tail}");
    }
    format!(
        "{}/{}",
        base.trim_end_matches('/'),
        tail.trim_start_matches('/')
    )
}

const HOP_BY_HOP: [&str; 8] = [
    "host",
    "connection",
    "keep-alive",
    "proxy-connection",
    "te",
    "transfer-encoding",
    "upgrade",
    "content-length",
];

/// The request as sent to the backend: the context's request without the
/// headers that belong to the client's connection.
pub fn outbound(request: &Message) -> Message {
    let mut message = request.clone();
    for header in HOP_BY_HOP {
        message.headers.remove(header);
    }
    message
}
