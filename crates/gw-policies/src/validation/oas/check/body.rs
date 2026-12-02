//! The message body (Apigee's page, "What content is validated?" and
//! `<ValidateMessageBody>`): a body the operation requires must exist; with
//! `<ValidateMessageBody>` true it is validated against the schema of its
//! media type, but only when the Content-Type is `application/json`. Any
//! other content type passes without its content being validated.

use super::super::config::Options;
use super::super::schema::Validator;
use super::super::spec::Spec;
use super::operation::Operation;
use gw_core::Message;
use serde_json::Value;

pub fn request(
    spec: &Spec,
    op: &Operation,
    message: &Message,
    options: &Options,
) -> Result<(), String> {
    let Some(body) = op.op.get("requestBody").map(|b| spec.deref(b)) else {
        return Ok(());
    };
    if message.body.is_empty() {
        return match body.get("required").and_then(Value::as_bool) {
            Some(true) => Err("A request body is required but none found.".to_string()),
            _ => Ok(()),
        };
    }
    match options.validate_body {
        true => content(spec, body.get("content"), message),
        false => Ok(()),
    }
}

/// Validate a JSON body against the `application/json` entry of a
/// `content` map; anything else passes.
pub fn content(spec: &Spec, content: Option<&Value>, message: &Message) -> Result<(), String> {
    let content_type = message.headers.get("Content-Type").unwrap_or_default();
    if !is_json(content_type) || message.body.is_empty() {
        return Ok(());
    }
    let Some(schema) = json_entry(content).and_then(|media| media.get("schema")) else {
        return Ok(());
    };
    let value: Value =
        serde_json::from_slice(&message.body).map_err(|e| format!("Unable to parse JSON - {e}"))?;
    Validator::new(spec).validate(schema, &value, "")
}

fn is_json(content_type: &str) -> bool {
    let media = content_type.split(';').next().unwrap_or_default();
    media.trim().eq_ignore_ascii_case("application/json")
}

/// The media type object for `application/json`, written with or without
/// parameters.
fn json_entry(content: Option<&Value>) -> Option<&Value> {
    let map = content?.as_object()?;
    map.iter()
        .find(|(media, _)| is_json(media))
        .map(|(_, entry)| entry)
}
