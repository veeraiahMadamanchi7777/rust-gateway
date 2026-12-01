//! `<JSONPayload>`: values selected by JSONPath expressions.

use super::config::{Check, Target};
use super::patterns::{error, patterns};
use gw_core::{ConfigError, Message};
use gw_kit::{ElementReader, JsonPath};

fn check(policy: &str, path: ElementReader) -> Result<Check, ConfigError> {
    let expression = path.text("Expression").unwrap_or_default();
    if expression.is_empty() {
        let detail = "Empty JSONPath expression";
        return Err(error(policy, "EmptyJSONPathExpression", detail));
    }
    let detail = format!("Failed to compile jsonpath {expression}. Context JSONPath");
    let parsed = JsonPath::parse(expression)
        .map_err(|_| error(policy, "JSONPathCompilationFailed", &detail))?;
    Ok(Check {
        target: Target::JsonPath(parsed),
        patterns: patterns(policy, &path)?,
    })
}

/// The checks of one `<JSONPayload>`. `escapeSlashCharacter` (default
/// true) escapes the forward slashes of the patterns; an escaped slash
/// matches a slash, so the attribute is checked and changes nothing.
pub fn json_checks(policy: &str, payload: &ElementReader) -> Result<Vec<Check>, ConfigError> {
    let escape = payload.attr("escapeSlashCharacter").unwrap_or("true");
    if !["true", "false"].contains(&escape.to_ascii_lowercase().as_str()) {
        let problem = format!("has escapeSlashCharacter `{escape}`, which must be true or false");
        return Err(ConfigError::new(policy, format!("<JSONPayload> {problem}")));
    }
    let paths = payload.children("JSONPath");
    paths.map(|path| check(policy, path)).collect()
}

/// The values the path selects in the body: a string as it is, anything
/// else as JSON text. `Err` holds why the body could not be parsed.
pub fn json_strings(message: &Message, path: &JsonPath) -> Result<Vec<String>, String> {
    let document: serde_json::Value =
        serde_json::from_slice(&message.body).map_err(|e| e.to_string())?;
    let text = |value: &serde_json::Value| match value {
        serde_json::Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    Ok(path.select(&document).into_iter().map(text).collect())
}
