//! `<AllowUnspecifiedParameters>`: with `<Header>`, `<Query>` or `<Cookie>`
//! false, a parameter of that kind the specification does not define fails
//! the policy. Names a security scheme of type `apiKey` reads count as
//! defined. Headers HTTP itself carries, and those OpenAPI 3.0 says a
//! parameter definition may not describe (`Accept`, `Content-Type`,
//! `Authorization`), are never unspecified.

use super::super::super::config::Options;
use super::super::super::spec::Spec;
use super::super::operation::Operation;
use super::super::security;
use super::{extract, Param};
use gw_core::Message;

const ALWAYS_ALLOWED: [&str; 13] = [
    "accept",
    "content-type",
    "authorization",
    "host",
    "content-length",
    "transfer-encoding",
    "connection",
    "keep-alive",
    "te",
    "expect",
    "user-agent",
    "accept-encoding",
    "cookie",
];

/// The names the specification defines, by location.
struct Defined<'a> {
    params: &'a [Param<'a>],
    keys: Vec<(String, String)>,
}

impl Defined<'_> {
    fn has(&self, location: &str, name: &str) -> bool {
        let same = |a: &str| match location {
            "header" => a.eq_ignore_ascii_case(name),
            _ => a == name,
        };
        let param = |p: &Param| p.location == location && same(p.name);
        let key = |(l, n): &(String, String)| l == location && same(n);
        self.params.iter().any(param) || self.keys.iter().any(key)
    }
}

pub fn check(
    spec: &Spec,
    op: &Operation,
    params: &[Param],
    message: &Message,
    options: &Options,
) -> Result<(), String> {
    let defined = Defined {
        params,
        keys: security::api_key_names(spec),
    };
    match unexpected(&defined, message, options).into_iter().next() {
        Some((kind, name)) => Err(format!(
            "{kind} '{name}' is unexpected on path '{}'.",
            op.template
        )),
        None => Ok(()),
    }
}

/// The parameters the options refuse, as `(kind, name)`.
fn unexpected(
    defined: &Defined,
    message: &Message,
    options: &Options,
) -> Vec<(&'static str, String)> {
    let mut found = Vec::new();
    if !options.allow_query {
        let base = |name: &str| name.split_once('[').map_or(name, |(b, _)| b).to_string();
        let bad =
            |name: &&String| !defined.has("query", name) && !defined.has("query", &base(name));
        let names = message.query.iter().map(|(name, _)| name).filter(bad);
        found.extend(names.map(|name| ("Query parameter", name.clone())));
    }
    if !options.allow_header {
        let standard = |name: &str| ALWAYS_ALLOWED.contains(&name.to_ascii_lowercase().as_str());
        let names = message.headers.iter().map(|(name, _)| name);
        let names = names.filter(|name| !standard(name) && !defined.has("header", name));
        found.extend(names.map(|name| ("Header", name.to_string())));
    }
    if !options.allow_cookie {
        let names = extract::cookies(message).into_iter().map(|(name, _)| name);
        let names = names.filter(|name| !defined.has("cookie", name));
        found.extend(names.map(|name| ("Cookie", name)));
    }
    found
}
