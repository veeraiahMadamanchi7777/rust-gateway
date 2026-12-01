//! The native side of the JavaScript object model: one dispatcher over
//! the request in hand. Arguments and results are text; values that have
//! a type (variables, message fields) travel as JSON.
//!
//! | op | a | b | c | result |
//! |---|---|---|---|---|
//! | `var.get` | name | | | the value, or nothing when unset |
//! | `var.set` | name | value | | |
//! | `var.remove` | name | | | |
//! | `flow` | | | | the flow constant, such as `PROXY_REQ_FLOW` |
//! | `print` | text | | | |
//! | `session.load`, `session.save` | (JSON) | | | `context.session` |
//! | `hash` | algorithm | data | encoding | the digest |
//! | `date` | format | zone | time | the formatted time |
//! | `xml` | text | | | see `xml_ops.rs` |
//! | `http.send`, `.poll`, `.wait`, `.any` | request or id | | | see `http_calls.rs` |
//! | `h.*`, `q.*`, `form.*`, `f.*` | message | name | value | see `message_ops.rs` |

use super::http_calls::HttpCalls;
use super::{crypto_ops, message_ops, variables, xml_ops};
use gw_core::{MessageContext, Variables};
use serde_json::Value as Json;
use std::time::{Instant, SystemTime};

/// Holds `context.session` between the policies of one request.
const SESSION: &str = "javascript.session";

/// One execution: the request it works on and what the script started.
pub struct Session {
    pub ctx: MessageContext,
    pub policy: String,
    pub http: HttpCalls,
    pub deadline: Instant,
}

type Reply = Result<Option<Json>, String>;

fn done() -> Reply {
    Ok(None)
}

impl Session {
    fn now(&self) -> SystemTime {
        let services = self.ctx.services();
        services.map_or_else(|_| SystemTime::now(), |s| s.clock.now())
    }

    /// `print()` output is kept, one line per call, in
    /// `javascript.<policy>.print`.
    fn print(&mut self, text: &str) {
        let variable = format!("javascript.{}.print", self.policy);
        let lines = match self.ctx.get(&variable) {
            Some(earlier) => format!("{earlier}\n{text}"),
            None => text.to_string(),
        };
        self.ctx.set(&variable, lines);
    }

    fn http(&mut self, action: &str, a: &str) -> Reply {
        let id = || {
            a.parse::<u32>()
                .map_err(|_| "httpClient: bad exchange".to_string())
        };
        match action {
            "send" => self.http.send(a).map(|id| Some(Json::from(id))),
            "poll" => Ok(self.http.poll(id()?)),
            "wait" => self.http.wait(id()?, self.deadline).map(Some),
            _ => self.http.any(self.deadline).map(Some),
        }
    }

    fn session(&mut self, action: &str, a: &str) -> Reply {
        if action == "save" {
            self.ctx.set(SESSION, a);
            return done();
        }
        let saved = self.ctx.get(SESSION).map(|v| v.to_string());
        Ok(saved.and_then(|text| serde_json::from_str(&text).ok()))
    }

    fn message(&mut self, op: &str, [a, b, c]: [&str; 3]) -> Reply {
        if op == "f.get" && b == "url" {
            return Ok(Some(Json::from(variables::url(&self.ctx, a))));
        }
        if op == "f.set" && b == "url" {
            let url: String = serde_json::from_str(c).map_err(|e| e.to_string())?;
            variables::set_url(&mut self.ctx, a, &url);
            return done();
        }
        let message = match a {
            "response" => &mut self.ctx.response,
            _ => &mut self.ctx.request,
        };
        Ok(message_ops::dispatch(message, op, b, c))
    }

    pub fn dispatch(&mut self, op: &str, [a, b, c]: [&str; 3]) -> Reply {
        let (family, action) = op.split_once('.').unwrap_or((op, ""));
        match family {
            "var" => Ok(variables::dispatch(&mut self.ctx, action, a, b)),
            "flow" => Ok(Some(Json::from(variables::flow(&self.ctx)))),
            "print" => {
                self.print(a);
                done()
            }
            "session" => self.session(action, a),
            "hash" => crypto_ops::hash(a, b, c).map(|digest| Some(Json::from(digest))),
            "date" => crypto_ops::date_format(a, b, c, self.now()).map(|text| Some(text.into())),
            "xml" => Ok(Some(xml_ops::view(a))),
            "http" => self.http(action, a),
            _ => self.message(op, [a, b, c]),
        }
    }
}
