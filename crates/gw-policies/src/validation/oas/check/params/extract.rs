//! The raw text of a parameter in the message, by location; `None` when
//! the message does not carry it.

use super::super::super::spec::percent_decode;
use super::super::operation::Operation;
use super::Param;
use gw_core::Message;

pub fn raw(op: &Operation, message: &Message, param: &Param) -> Option<Vec<String>> {
    let values = match param.location {
        "path" => path(op, param),
        "query" => query(message, param),
        "header" => message
            .headers
            .get_all(param.name)
            .into_iter()
            .map(str::to_string)
            .collect(),
        "cookie" => cookies(message)
            .into_iter()
            .filter(|(name, _)| name == param.name)
            .map(|(_, value)| value)
            .collect(),
        _ => Vec::new(),
    };
    (!values.is_empty()).then_some(values)
}

/// A path variable, decoded, without the `label` (`.`) or `matrix`
/// (`;name=`) prefix its style adds.
fn path(op: &Operation, param: &Param) -> Vec<String> {
    let found = op.path_values.iter().find(|(name, _)| name == param.name);
    let Some((_, value)) = found else {
        return Vec::new();
    };
    let value = percent_decode(value);
    let matrix = format!(";{}=", param.name);
    let stripped = match param.style().0 {
        "label" => value.strip_prefix('.').unwrap_or(&value).to_string(),
        "matrix" => value
            .strip_prefix(&matrix)
            .unwrap_or(&value)
            .replace(&matrix, ","),
        _ => value,
    };
    vec![stripped]
}

/// Every value of the query parameter; for `deepObject`, each
/// `name[key]=value` as `key=value`.
fn query(message: &Message, param: &Param) -> Vec<String> {
    if param.style().0 == "deepObject" {
        let prefix = format!("{}[", param.name);
        return message
            .query
            .iter()
            .filter_map(|(name, value)| {
                let key = name.strip_prefix(&prefix)?.strip_suffix(']')?;
                Some(format!("{key}={value}"))
            })
            .collect();
    }
    let named = message.query.iter().filter(|(name, _)| name == param.name);
    named.map(|(_, value)| value.clone()).collect()
}

/// The cookies of every `Cookie` header, as `name=value` pairs.
pub fn cookies(message: &Message) -> Vec<(String, String)> {
    message
        .headers
        .get_all("Cookie")
        .into_iter()
        .flat_map(|header| header.split(';'))
        .filter_map(|pair| {
            let (name, value) = pair.trim().split_once('=')?;
            Some((name.trim().to_string(), value.trim().to_string()))
        })
        .collect()
}
