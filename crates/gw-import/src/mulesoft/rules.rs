//! The `rules` of a Flex route or policy binding (and API Manager's
//! resource pointcuts, which the reader turns into the same shape):
//! `path`, `methods` and `host`, each a regular expression in MuleSoft.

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
    if fields.value("headers").is_some() {
        return Err("a rule on headers is not translated".into());
    }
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
