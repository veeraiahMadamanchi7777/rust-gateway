//! The `rules` of a Flex route or policy binding (and API Manager's
//! resource pointcuts, which the reader turns into the same shape):
//! `path`, `methods`, `host` and `headers`, each a regular expression in
//! MuleSoft.

use super::paths;
use crate::fields::Fields;
use serde_json::Value;

#[derive(Debug, Clone, Default)]
pub struct Rule {
    /// The path regular expression, as written.
    pub path: Option<String>,
    /// Upper-case verbs; empty means every verb.
    pub methods: Vec<String>,
    pub hosts: Vec<String>,
    /// Header names and the regular expression each value must match.
    pub headers: Vec<(String, String)>,
}

/// `headers: {x-test: "true|yes"}`: each name with its value's regular
/// expression; YAML's `true` or `5` is read as its text.
fn headers(value: Option<Value>) -> Result<Vec<(String, String)>, String> {
    let map = match value {
        None => return Ok(Vec::new()),
        Some(Value::Object(map)) => map,
        Some(_) => return Err("the headers rule is not a map of names to values".into()),
    };
    let name_ok = |n: &str| {
        !n.is_empty()
            && n.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
    };
    let mut found = Vec::new();
    for (name, value) in map {
        let regex = match value {
            Value::String(text) => text,
            Value::Bool(_) | Value::Number(_) => value.to_string(),
            _ => return Err(format!("the headers rule for `{name}` is not a value")),
        };
        if !name_ok(&name) || regex.contains('"') {
            return Err(format!(
                "the headers rule `{name}: {regex}` is not translated"
            ));
        }
        found.push((name.to_lowercase(), regex));
    }
    Ok(found)
}

fn host(text: &str) -> Result<String, String> {
    let fine = |c: char| c.is_ascii_alphanumeric() || ".-*:".contains(c);
    match text.chars().all(fine) {
        true => Ok(text.to_string()),
        false => Err(format!("the host rule `{text}` is not a host name")),
    }
}

fn methods(fields: &mut Fields) -> Result<Vec<String>, String> {
    let mut verbs = Vec::new();
    for regex in fields.strings("methods").unwrap_or_default() {
        let found = paths::methods(&regex);
        verbs.extend(found.ok_or(format!("the methods rule `{regex}` is not a list of verbs"))?);
    }
    Ok(verbs)
}

/// One rule; why not, when it selects by something the kit does not
/// translate.
pub fn read(value: &Value) -> Result<Rule, String> {
    let mut fields = Fields::new(value);
    let headers = headers(fields.value("headers"))?;
    let path = fields.string("path");
    let methods = methods(&mut fields)?;
    let hosts = match fields.string("host") {
        Some(text) => vec![host(&text)?],
        None => Vec::new(),
    };
    if let Some(field) = fields.unread().first() {
        return Err(format!("`{field}` in a rule is not translated"));
    }
    if let Some(problem) = fields.problems().first() {
        return Err(problem.clone());
    }
    Ok(Rule {
        path,
        methods,
        hosts,
        headers,
    })
}

/// Every rule of a list; an absent or empty list is one rule that takes
/// every call.
pub fn read_all(value: Option<Value>) -> Result<Vec<Rule>, String> {
    let list = value
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default();
    match list.is_empty() {
        true => Ok(vec![Rule::default()]),
        false => list.iter().map(read).collect(),
    }
}
