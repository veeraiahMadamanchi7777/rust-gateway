//! The `pattern` regular expressions of a specification, compiled when it
//! is deployed. Apigee's page ("Using patterns in schema"): a pattern within
//! the subset JSON Schema recommends that does not compile fails the
//! deployment; one using features outside it (lookarounds, backreferences,
//! conditionals) is not checked then and fails only when it is used.

use fancy_regex::Regex;
use serde_json::Value;
use std::collections::HashMap;

pub enum Pattern {
    Ready(Regex),
    /// Outside the recommended subset and not compilable: fails when used.
    Broken(String),
}

#[derive(Default)]
pub struct Patterns(HashMap<String, Pattern>);

impl Patterns {
    /// Whether `text` matches `pattern` (found anywhere in the text, as
    /// JSON Schema says); an error when the pattern cannot be applied.
    pub fn matches(&self, pattern: &str, text: &str) -> Result<bool, String> {
        let compiled;
        let found = match self.0.get(pattern) {
            Some(found) => found,
            None => {
                compiled = compile(pattern).unwrap_or_else(Pattern::Broken);
                &compiled
            }
        };
        match found {
            Pattern::Ready(regex) => regex.is_match(text).map_err(|e| e.to_string()),
            Pattern::Broken(reason) => {
                Err(format!("pattern '{pattern}' cannot be applied: {reason}"))
            }
        }
    }

    /// Compile every `pattern` string of the document.
    pub fn collect(&mut self, node: &Value) -> Result<(), String> {
        match node {
            Value::Array(items) => items.iter().try_for_each(|item| self.collect(item)),
            Value::Object(map) => {
                map.iter()
                    .try_for_each(|(key, value)| match (key.as_str(), value) {
                        ("example" | "examples", _) => Ok(()),
                        ("pattern", Value::String(text)) => self.add(text),
                        _ => self.collect(value),
                    })
            }
            _ => Ok(()),
        }
    }

    fn add(&mut self, text: &str) -> Result<(), String> {
        if !self.0.contains_key(text) {
            self.0.insert(text.to_string(), compile(text)?);
        }
        Ok(())
    }
}

fn compile(text: &str) -> Result<Pattern, String> {
    match Regex::new(text) {
        Ok(regex) => Ok(Pattern::Ready(regex)),
        Err(e) if outside_subset(text) => Ok(Pattern::Broken(e.to_string())),
        Err(e) => Err(format!("the pattern '{text}' does not compile: {e}")),
    }
}

/// Lookarounds, conditionals, backreferences and octal escapes: features
/// JSON Schema Core advises schema authors against.
fn outside_subset(text: &str) -> bool {
    const GROUPS: [&str; 5] = ["(?=", "(?!", "(?<=", "(?<!", "(?("];
    let bytes = text.as_bytes();
    let escaped_digit = bytes
        .windows(2)
        .any(|pair| pair[0] == b'\\' && pair[1].is_ascii_digit());
    GROUPS.iter().any(|group| text.contains(group)) || escaped_digit
}
