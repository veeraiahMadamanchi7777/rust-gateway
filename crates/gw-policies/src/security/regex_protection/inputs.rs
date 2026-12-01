//! What each check screens in a message.

use super::config::{RegexConfig, Target};
use super::faults::{Failure, EXECUTION_FAILED, VARIABLE_RESOLUTION_FAILED};
use super::json::json_strings;
use gw_core::{Message, MessageContext, Variables};

/// The values to screen, or the fault that getting them raised.
pub type Inputs = Result<Vec<String>, Failure>;

/// The media type of the message, lower-cased, without its parameters.
fn media_type(message: &Message) -> String {
    let header = message.headers.get("Content-Type").unwrap_or_default();
    let media = header.split(';').next().unwrap_or_default();
    media.trim().to_ascii_lowercase()
}

fn is_json(media: &str) -> bool {
    media == "application/json" || media.ends_with("+json")
}

fn is_xml(media: &str) -> bool {
    ["application/xml", "text/xml"].contains(&media) || media.ends_with("+xml")
}

/// A query parameter as the client meant it: percent-decoded.
fn decoded(value: &str) -> String {
    let pairs = gw_kit::form::decode(&format!("v={value}"));
    pairs.into_iter().map(|(_, text)| text).collect()
}

fn named(pairs: Vec<(String, String)>, name: &str) -> Vec<String> {
    let matching = pairs.into_iter().filter(|(n, _)| n == name);
    matching.map(|(_, value)| value).collect()
}

fn variable(config: &RegexConfig, ctx: &MessageContext, name: &str) -> Inputs {
    match ctx.get(name).filter(|value| !value.is_null()) {
        Some(value) => Ok(vec![value.to_string()]),
        // An unresolved variable that is ignored counts as an empty string.
        None if config.ignore_unresolved => Ok(vec![String::new()]),
        None => Err(Failure::new(VARIABLE_RESOLUTION_FAILED, &[name])),
    }
}

/// A payload is screened only when the message says it is of that type
/// and has content; one that then cannot be parsed fails the policy.
fn payload(config: &RegexConfig, message: &Message, target: &Target) -> Inputs {
    let media = media_type(message);
    let parsed = match target {
        Target::JsonPath(path) if is_json(&media) => json_strings(message, path),
        Target::XPath(query) if is_xml(&media) => query.values(&message.content()),
        _ => return Ok(Vec::new()),
    };
    parsed.map_err(|reason| Failure::new(EXECUTION_FAILED, &[&config.name, &reason]))
}

pub fn inputs(
    config: &RegexConfig,
    ctx: &MessageContext,
    message: &Message,
    target: &Target,
) -> Inputs {
    let headers = |name: &str| message.headers.get_all(name).into_iter();
    Ok(match target {
        Target::UriPath => vec![message.path.clone()],
        Target::QueryParam(name) => {
            let values = named(message.query.clone(), name);
            values.iter().map(|value| decoded(value)).collect()
        }
        Target::Header(name) => headers(name).map(str::to_string).collect(),
        Target::FormParam(name) => match media_type(message).as_str() {
            "application/x-www-form-urlencoded" => named(gw_kit::form_params(message), name),
            _ => Vec::new(),
        },
        Target::Variable(name) => return variable(config, ctx, name),
        Target::JsonPath(_) | Target::XPath(_) if message.body.is_empty() => Vec::new(),
        Target::JsonPath(_) | Target::XPath(_) => return payload(config, message, target),
    })
}
