//! The `name:value` entries of Kong's transformer plugins, and their
//! values as Apigee message templates. Kong renders `$(...)` as a Lua
//! expression (app/_includes/plugins/request-response-transformer/
//! templates.md); the ones that read one header or query parameter
//! become `{request.header.x}` and `{request.queryparam.x}`, any other is
//! Lua and is not translated.

use crate::prelude::*;

/// One entry: the name, and the value as a message template.
pub struct Pair {
    pub name: String,
    pub value: String,
}

/// `headers.X`, `headers["X"]`, `query_params.X`, `query_params["X"]`.
fn variable(expression: &str) -> Option<String> {
    let sources = [
        ("headers", "request.header"),
        ("query_params", "request.queryparam"),
    ];
    let expression = expression.trim();
    for (kong, apigee) in sources {
        let Some(rest) = expression.strip_prefix(kong) else {
            continue;
        };
        let name = match rest.strip_prefix('.') {
            Some(name) => name,
            None => rest.strip_prefix("[\"")?.strip_suffix("\"]")?,
        };
        let fine = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        return (!name.is_empty() && name.chars().all(fine)).then(|| format!("{apigee}.{name}"));
    }
    None
}

/// A placeholder a start-up script fills in, such as Supabase's
/// `$LUA_AUTH_EXPR`: the file does not hold the real value.
fn placeholder(value: &str) -> bool {
    let rest = value.strip_prefix('$').unwrap_or_default();
    let upper = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
    !rest.is_empty() && rest.chars().all(upper)
}

/// The value as an Apigee message template.
pub fn template(value: &str) -> Result<String, Skip> {
    let value = value.trim();
    if placeholder(value) {
        return Err(Skip::because(format!(
            "the value `{value}` is a placeholder filled in before Kong starts (Supabase's \
             kong.yml fills such placeholders with Lua expressions); put the real value in the \
             file and import it again"
        )));
    }
    if value.contains(['{', '}']) {
        return Err(Skip::because(format!(
            "the value `{value}` holds braces, which an Apigee message template reads as a \
             variable; set it by hand"
        )));
    }
    let (mut out, mut rest) = (String::new(), value);
    while let Some(start) = rest.find("$(") {
        let end = rest[start..].find(')').map(|e| start + e);
        let end = end.ok_or(Skip::because(format!(
            "the template `{value}` is not closed"
        )))?;
        let expression = &rest[start + 2..end];
        let name = variable(expression).ok_or(Skip::because(format!(
            "the template `{value}` is Lua, which is not translated: rewrite it by hand"
        )))?;
        out.push_str(&rest[..start]);
        out.push_str(&format!("{{{name}}}"));
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// `name:value` entries (Kong splits at the first colon; the value may
/// be empty only where the plugin takes names alone).
pub fn pairs(entries: Vec<String>) -> Result<Vec<Pair>, Skip> {
    let mut found = Vec::new();
    for entry in entries {
        let (name, value) = entry.split_once(':').unwrap_or((&entry, ""));
        let value = template(value.trim_start_matches(':'))?;
        found.push(Pair {
            name: name.to_string(),
            value,
        });
    }
    Ok(found)
}
