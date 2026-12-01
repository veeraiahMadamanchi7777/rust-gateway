//! Message access for scripts. `kind` is `h` (headers), `q` (query
//! parameters) or `form` (form parameters); each has `.get` (every value
//! of a name, as an array), `.set`, `.del` and `.names`. `f.get` and
//! `f.set` read and write one field: `content`, `method`, `path`, `url`,
//! `status` or `reason` (`url` is handled in `variables.rs`).

use gw_core::Message;
use gw_kit::form;
use serde_json::{json, Value as Json};

type Pairs = Vec<(String, String)>;

pub fn dispatch(message: &mut Message, op: &str, name: &str, value: &str) -> Option<Json> {
    let (kind, action) = op.split_once('.')?;
    match kind {
        "f" if action == "get" => Some(field(message, name)),
        "f" => {
            set_field(message, name, serde_json::from_str(value).ok()?);
            None
        }
        "h" => headers(message, action, name, value),
        "q" => pairs(&mut message.query, action, name, value),
        "form" => {
            let mut params = form::read(message);
            let result = pairs(&mut params, action, name, value);
            if matches!(action, "set" | "del") {
                form::write(message, &params);
            }
            result
        }
        _ => None,
    }
}

fn headers(message: &mut Message, action: &str, name: &str, value: &str) -> Option<Json> {
    match action {
        "get" => {
            let values = message.headers.get_all(name);
            (!values.is_empty()).then(|| json!(values))
        }
        "names" => {
            let mut names: Vec<&str> = Vec::new();
            for (name, _) in message.headers.iter() {
                if !names.iter().any(|n| n.eq_ignore_ascii_case(name)) {
                    names.push(name);
                }
            }
            Some(json!(names))
        }
        "set" => {
            message.headers.set(name, value);
            None
        }
        _ => {
            message.headers.remove(name);
            None
        }
    }
}

fn pairs(list: &mut Pairs, action: &str, name: &str, value: &str) -> Option<Json> {
    match action {
        "get" => {
            let values: Vec<&str> = list
                .iter()
                .filter(|(n, _)| n == name)
                .map(|(_, v)| v.as_str())
                .collect();
            (!values.is_empty()).then(|| json!(values))
        }
        "names" => {
            let mut names: Vec<&str> = Vec::new();
            for (name, _) in list.iter() {
                if !names.contains(&name.as_str()) {
                    names.push(name);
                }
            }
            Some(json!(names))
        }
        _ => {
            list.retain(|(n, _)| n != name);
            if action == "set" {
                list.push((name.to_string(), value.to_string()));
            }
            None
        }
    }
}

fn field(message: &Message, name: &str) -> Json {
    match name {
        "content" => json!(message.content()),
        "method" => json!(message.verb),
        "path" => json!(message.path),
        "url" => json!(message.uri()),
        "status" => json!(message.status),
        _ => json!(message.reason),
    }
}

fn set_field(message: &mut Message, name: &str, value: Json) {
    let text = match &value {
        Json::String(text) => text.clone(),
        other => other.to_string(),
    };
    match name {
        "content" => message.body = text.into_bytes(),
        "method" => message.verb = text,
        "path" | "url" => message.path = text,
        "status" => message.status = text.parse().unwrap_or(message.status),
        _ => message.reason = text,
    }
}
