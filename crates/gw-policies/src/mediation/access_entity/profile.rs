//! Entity profiles as AccessEntity stores them in its variable.
//!
//! Records are read from the `EntityStore` at organization scope and are
//! expected in the shape of Apigee's management API:
//!
//! - `Developer`: `{ "email", "developerId", "firstName", ... }`
//! - `App`: `{ "appId", "name", "developerId", "credentials": [
//!   { "consumerKey", "apiProducts": [ { "apiproduct": "<name>" } ] } ] }`
//! - `ApiProduct`: `{ "name", ... }`
//!
//! The XML form names each element after the JSON key with its first
//! letter in upper case (`email` becomes `<Email>`), under a root of
//! `<Developer>`, `<App>`, `<ApiProduct>` or `<Credential>`. The JSON form
//! wraps the record in an object keyed by that root name.

use serde_json::{json, Value as Json};

pub fn render(root: &str, body: &Json, as_json: bool) -> String {
    if as_json {
        return json!({ root: body }).to_string();
    }
    let mut out = String::new();
    write(root, body, &mut out);
    out
}

fn capitalized(key: &str) -> String {
    let mut chars = key.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn write(name: &str, value: &Json, out: &mut String) {
    match value {
        Json::Array(items) => items.iter().for_each(|item| write(name, item, out)),
        Json::Object(map) => {
            out.push_str(&format!("<{name}>"));
            for (key, child) in map {
                write(&capitalized(key), child, out);
            }
            out.push_str(&format!("</{name}>"));
        }
        Json::Null => out.push_str(&format!("<{name}/>")),
        Json::String(text) => out.push_str(&format!("<{name}>{}</{name}>", escape(text))),
        other => out.push_str(&format!("<{name}>{other}</{name}>")),
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
