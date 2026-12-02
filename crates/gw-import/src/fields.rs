//! Typed, tracked access to a plugin's (or any source object's)
//! configuration. Whatever the translation did not read, and that is not
//! at a declared default, is reported: a translation cannot silently
//! ignore configuration. A field of the wrong type is recorded as a
//! problem and reads as absent.

use serde_json::{Map, Value};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Default)]
pub struct Fields {
    map: Map<String, Value>,
    read: BTreeSet<String>,
    defaults: Vec<(String, String)>,
    problems: Vec<String>,
}

/// A value as it is compared with a declared default: strings as they
/// are, everything else as compact JSON (`true`, `5`, `["http","https"]`).
fn rendered(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

impl Fields {
    /// The fields of a JSON object; anything else has none.
    pub fn new(value: &Value) -> Fields {
        let map = value.as_object().cloned().unwrap_or_default();
        Fields {
            map,
            ..Fields::default()
        }
    }

    /// The raw value, marked as read. `None` when absent or null.
    pub fn value(&mut self, name: &str) -> Option<Value> {
        self.read.insert(name.to_string());
        self.map.get(name).filter(|v| !v.is_null()).cloned()
    }

    fn typed<T>(&mut self, name: &str, what: &str, get: impl Fn(&Value) -> Option<T>) -> Option<T> {
        let value = self.value(name)?;
        let found = get(&value);
        if found.is_none() {
            self.problems.push(format!("`{name}` is not {what}"));
        }
        found
    }

    pub fn string(&mut self, name: &str) -> Option<String> {
        self.typed(name, "a string", |v| v.as_str().map(str::to_string))
    }

    /// A list of strings; a single string reads as a list of one.
    pub fn strings(&mut self, name: &str) -> Option<Vec<String>> {
        let list = |v: &Value| match v {
            Value::String(one) => Some(vec![one.clone()]),
            Value::Array(items) => items
                .iter()
                .map(|i| i.as_str().map(str::to_string))
                .collect(),
            _ => None,
        };
        self.typed(name, "a list of strings", list)
    }

    /// A whole number; a string of digits is accepted.
    pub fn int(&mut self, name: &str) -> Option<i64> {
        let number = |v: &Value| v.as_i64().or_else(|| v.as_str()?.trim().parse().ok());
        self.typed(name, "a whole number", number)
    }

    pub fn bool(&mut self, name: &str) -> Option<bool> {
        self.typed(name, "true or false", Value::as_bool)
    }

    /// The nested object at `name`, with its own tracking.
    pub fn object(&mut self, name: &str) -> Option<Fields> {
        self.typed(name, "an object", |v| v.is_object().then(|| Fields::new(v)))
    }

    /// Values that need no report when left unread: `("key_in_body",
    /// "false")`. Strings are written without quotes.
    pub fn defaults(&mut self, defaults: &[(&str, &str)]) {
        let pairs = defaults.iter().map(|(k, v)| (k.to_string(), v.to_string()));
        self.defaults.extend(pairs);
    }

    /// Fields that are deliberately not translated and need no report
    /// (identity metadata such as `id` and `tags`, or settings the
    /// translation replaced as a whole and reported itself).
    pub fn covered(&mut self, names: &[&str]) {
        self.read.extend(names.iter().map(|n| n.to_string()));
    }

    fn at_default(&self, name: &str, value: &Value) -> bool {
        let text = rendered(value);
        let declared = self.defaults.iter().filter(|(k, _)| k == name);
        value.is_null() || declared.into_iter().any(|(_, v)| *v == text)
    }

    /// The names of the fields that were neither read nor at a default.
    pub fn unread(&self) -> Vec<String> {
        let unread = self.map.iter().filter(|(k, _)| !self.read.contains(*k));
        let reportable = unread.filter(|(k, v)| !self.at_default(k, v));
        reportable.map(|(k, _)| k.clone()).collect()
    }

    /// The report lines for the unread fields.
    pub fn unread_notes(&self) -> Vec<String> {
        let line = |name: String| format!("`{name}` was not translated");
        self.unread().into_iter().map(line).collect()
    }

    /// Fields of the wrong type.
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
