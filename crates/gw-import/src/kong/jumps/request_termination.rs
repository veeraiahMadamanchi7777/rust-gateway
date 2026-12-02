//! Kong `request-termination` to RaiseFault: the call is answered with
//! `status_code` (503 by default) and `{"message": ...}` as JSON, or with
//! the raw `body`; with a `trigger`, only calls carrying that header or
//! query parameter. Kong runs it last of the request plugins (priority 2).

use super::literal;
use crate::prelude::*;

/// Kong's message for a status when none is configured (handler.lua).
const DEFAULT_MESSAGES: [(i64, &str); 6] = [
    (401, "Unauthorized"),
    (404, "Not found"),
    (405, "Method not allowed"),
    (500, "An unexpected error occurred"),
    (502, "Bad Gateway"),
    (503, "Service unavailable"),
];

/// What Kong sends: the raw body and its type, or the message as JSON.
fn answer(cfg: &mut Fields, status: i64) -> Option<(Option<String>, String)> {
    if let Some(body) = cfg.string("body") {
        return Some((cfg.string("content_type"), body));
    }
    let known = DEFAULT_MESSAGES.iter().find(|(s, _)| *s == status);
    let message = cfg.string("message").or(known.map(|(_, m)| m.to_string()))?;
    let json = serde_json::json!({ "message": message }).to_string();
    Some((Some("application/json; charset=utf-8".into()), json))
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    if cfg.bool("echo").unwrap_or(false) {
        return Err(Skip::because(
            "echo, which sends a copy of the request back for debugging, is not translated",
        ));
    }
    let status = cfg.int("status_code").unwrap_or(503);
    let answer = answer(cfg, status);
    let trigger = cfg.string("trigger");
    let mut refused = Ok(());
    let build = |p: &mut Node| {
        let set = p.path("FaultResponse/Set");
        if let Some((content_type, text)) = &answer {
            refused = literal::payload(set, content_type.as_deref(), text);
        }
        set.child("StatusCode").text(status.to_string());
        p.child("IgnoreUnresolvedVariables").text("true");
    };
    match &trigger {
        Some(name) => {
            let when = format!(
                "request.header.{name} != null OR request.queryparam.{name} != null"
            );
            out.policy_if(Stage::Request, "RaiseFault", when, build);
        }
        None => {
            out.policy(Stage::Request, "RaiseFault", build);
        }
    }
    refused
}
