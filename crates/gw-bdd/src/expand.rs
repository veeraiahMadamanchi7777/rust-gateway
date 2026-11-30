//! `${name}` placeholders in step text, tables and docstrings. Only names
//! the scenario has set are replaced (`${key}`, `${secret}`,
//! `${<app>.key}`, `${backend}`, ...); anything else is left as written,
//! so Apigee's own `{variable}` templates pass through untouched.

use std::collections::BTreeMap;

pub fn expand(text: &str, vars: &BTreeMap<String, String>) -> String {
    let mut out = text.to_string();
    for (name, value) in vars {
        out = out.replace(&format!("${{{name}}}"), value);
    }
    out
}
