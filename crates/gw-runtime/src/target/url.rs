//! Builds the outbound request for a target call.

use super::properties::TargetProperties;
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
/// is false. `retain.queryparams` decides which parameters are kept.
pub fn tail(ctx: &MessageContext, properties: &TargetProperties) -> String {
    let mut tail = String::new();
    if enabled(ctx, "target.copy.pathsuffix") {
        if let Some(suffix) = ctx.get("proxy.pathsuffix") {
            tail.push_str(&suffix.to_string());
        }
    }
    let kept = |(name, _): &&(String, String)| properties.query.keeps(name);
    let pairs: Vec<String> = ctx.request.query.iter().filter(kept).map(pair).collect();
    if enabled(ctx, "target.copy.queryparams") && !pairs.is_empty() {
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

const HOP_BY_HOP: [&str; 6] = [
    "connection",
    "keep-alive",
    "proxy-connection",
    "te",
    "transfer-encoding",
    "upgrade",
];

/// The request as sent to the backend: the context's request without the
/// headers that belong to the client's connection, and without those
/// `request.retain.headers` drops. A streamed body keeps its
/// `Content-Length`; a buffered one gets its own. The Host header names
/// the target unless `use.proxy.host.header.with.target.uri` is false.
pub fn outbound(request: &Message, properties: &TargetProperties, streamed: bool) -> Message {
    let mut message = request.clone();
    if properties.target_host_header {
        message.headers.remove("host");
    }
    for header in HOP_BY_HOP {
        message.headers.remove(header);
    }
    if !streamed {
        message.headers.remove("content-length");
    }
    keep_only(&mut message, |name| {
        let framing = ["content-length", "host"]
            .iter()
            .any(|f| name.eq_ignore_ascii_case(f));
        properties.request_headers.keeps(name) || framing
    });
    message
}

/// Drop the headers `keeps` refuses.
pub fn keep_only(message: &mut Message, keeps: impl Fn(&str) -> bool) {
    let names: Vec<String> = message.headers.iter().map(|(n, _)| n.to_string()).collect();
    for name in names.iter().filter(|name| !keeps(name)) {
        message.headers.remove(name);
    }
}
