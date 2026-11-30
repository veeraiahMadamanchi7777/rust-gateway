//! The native side of the JavaScript object model: one dispatcher over
//! the message context. Arguments and results are text; values that have
//! a type (variables, message fields) travel as JSON.
//!
//! | op | a | b | c | result |
//! |---|---|---|---|---|
//! | `var.get` | name | | | the value, or nothing when unset |
//! | `var.set` | name | value | | |
//! | `var.remove` | name | | | |
//! | `flow` | | | | the flow constant, such as `PROXY_REQ_FLOW` |
//! | `print` | text | | | |
//! | `h.*`, `q.*`, `form.*`, `f.*` | message | name | value | see `message_ops.rs` |

use super::message_ops;
use gw_core::{MessageContext, Value, Variables};
use gw_kit::set_variable;
use serde_json::Value as Json;

pub fn dispatch(
    ctx: &mut MessageContext,
    policy: &str,
    op: &str,
    [a, b, c]: [&str; 3],
) -> Option<String> {
    match op {
        "var.get" => ctx.get(a).map(|value| to_json(&value).to_string()),
        "var.set" => {
            set_variable(ctx, a, from_json(serde_json::from_str(b).ok()?));
            None
        }
        "var.remove" => {
            ctx.remove(a);
            None
        }
        "flow" => Some(Json::from(flow(ctx)).to_string()),
        "print" => {
            print(ctx, policy, a);
            None
        }
        _ => {
            let message = match a {
                "response" => &mut ctx.response,
                _ => &mut ctx.request,
            };
            message_ops::dispatch(message, op, b, c).map(|json| json.to_string())
        }
    }
}

/// The value of `context.flow`. The runtime may set the `context.flow`
/// variable (for target flows); otherwise the proxy flows are assumed.
fn flow(ctx: &MessageContext) -> String {
    let default = match ctx.in_response {
        true => "PROXY_RESP_FLOW",
        false => "PROXY_REQ_FLOW",
    };
    ctx.get("context.flow")
        .map_or(default.to_string(), |v| v.to_string())
}

/// `print()` output is kept, one line per call, in
/// `javascript.<policy>.print` for the trace to show.
fn print(ctx: &mut MessageContext, policy: &str, text: &str) {
    let variable = format!("javascript.{policy}.print");
    let lines = match ctx.get(&variable) {
        Some(earlier) => format!("{earlier}\n{text}"),
        None => text.to_string(),
    };
    ctx.set(&variable, lines);
}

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
