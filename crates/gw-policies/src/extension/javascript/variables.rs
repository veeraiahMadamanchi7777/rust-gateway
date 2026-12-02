//! Flow variables as a script sees them: `context.getVariable` and
//! friends, `context.flow` and the `url` of a request.

use gw_core::{MessageContext, Value, Variables};
use gw_kit::{form, remove_variable, try_set_variable, MessageReach};
use serde_json::Value as Json;

fn to_json(value: &Value) -> Json {
    match value {
        Value::Null => Json::Null,
        Value::Bool(b) => Json::from(*b),
        Value::Int(i) => Json::from(*i),
        Value::Float(f) => Json::from(*f),
        Value::Str(s) => Json::from(s.as_str()),
    }
}

fn from_json(json: Json) -> Value {
    match json {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::Bool(b),
        Json::Number(n) => match n.as_i64() {
            Some(i) => Value::Int(i),
            None => Value::Float(n.as_f64().unwrap_or_default()),
        },
        Json::String(s) => Value::Str(s),
        other => Value::Str(other.to_string()),
    }
}

/// Message variables the context does not resolve by itself:
/// `<message>.formparam.<name>` and `<message>.header.<name>.values.string`
/// (every value of the header, comma separated) and `.values.count`.
fn message_part(ctx: &MessageContext, name: &str) -> Option<Json> {
    let (prefix, rest) = name.split_once('.')?;
    let message = match prefix {
        "request" => &ctx.request,
        "response" => &ctx.response,
        "message" => ctx.current_message(),
        _ => ctx.messages.get(prefix)?,
    };
    if let Some(param) = rest.strip_prefix("formparam.") {
        let pairs = form::read(message);
        let found = pairs.into_iter().find(|(n, _)| n == param);
        return found.map(|(_, value)| Json::from(value));
    }
    let header = rest.strip_prefix("header.")?;
    let (header, what) = header.split_once(".values")?;
    let values = message.headers.get_all(header);
    match what {
        ".count" => Some(Json::from(values.len())),
        "" | ".string" if !values.is_empty() => Some(Json::from(values.join(","))),
        _ => None,
    }
}

/// `var.get`, `var.set` (the value as JSON) and `var.remove`. Setting or
/// removing a read-only variable is an error the script sees thrown.
pub fn dispatch(
    ctx: &mut MessageContext,
    action: &str,
    name: &str,
    value: &str,
) -> Result<Option<Json>, String> {
    let written = match action {
        "get" => {
            let found = ctx.get(name).map(|value| to_json(&value));
            return Ok(found.or_else(|| message_part(ctx, name)));
        }
        "set" => match serde_json::from_str(value) {
            Ok(json) => try_set_variable(ctx, name, from_json(json), MessageReach::AllMessages),
            Err(_) => return Ok(None),
        },
        _ => remove_variable(ctx, name),
    };
    written
        .map(|()| None)
        .map_err(|refused| refused.to_string())
}

/// The value of `context.flow`: the stage the runtime has entered;
/// without one the proxy flows are assumed.
pub fn flow(ctx: &MessageContext) -> String {
    let default = match ctx.in_response {
        true => "PROXY_RESP_FLOW",
        false => "PROXY_REQ_FLOW",
    };
    let stage = ctx.info().stage.map(|stage| stage.name());
    stage.unwrap_or(default).to_string()
}

/// `request.url`: `protocol://host:port/path?queryParams`. In the target
/// flows it is the target URL once a policy has set one.
pub fn url(ctx: &MessageContext, which: &str) -> String {
    let text = |name: &str| ctx.get(name).map(|v| v.to_string());
    let target = flow(ctx).starts_with("TARGET").then(|| text("target.url"));
    if let Some(url) = target.flatten().filter(|_| which == "request") {
        return url;
    }
    let scheme = text("client.scheme").filter(|s| !s.is_empty());
    let host = ctx.request.headers.get("host").unwrap_or("localhost");
    let scheme = scheme.unwrap_or_else(|| "http".to_string());
    format!("{scheme}://{host}{}", ctx.request.uri())
}

/// Setting `request.url` decides the whole URL of the target call (the
/// `target.url` variable) and the request's path and query parameters.
pub fn set_url(ctx: &mut MessageContext, which: &str, url: &str) {
    if which != "request" {
        return;
    }
    ctx.set("target.url", url);
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let uri = rest.find(['/', '?']).map_or("/", |start| &rest[start..]);
    let (path, query) = uri.split_once('?').unwrap_or((uri, ""));
    ctx.request.path = path.to_string();
    ctx.request.query = form::decode(query);
}
