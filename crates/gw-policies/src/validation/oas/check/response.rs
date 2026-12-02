//! A response (Apigee's page, "What content is validated?"): the response
//! object for its status code, or `default`; the headers it declares must
//! be present and match their schemas; with `<ValidateMessageBody>` true,
//! a JSON body is validated against the schema of its media type.

use super::super::config::Options;
use super::super::schema::Validator;
use super::super::spec::Spec;
use super::body;
use super::operation::Operation;
use super::params::coerce;
use gw_core::Message;
use serde_json::Value;

pub fn validate(
    spec: &Spec,
    op: &Operation,
    message: &Message,
    options: &Options,
) -> Result<(), String> {
    let Some(responses) = op.op.get("responses") else {
        return Ok(());
    };
    let status = message.status.to_string();
    let chosen = responses.get(&status).or_else(|| responses.get("default"));
    let Some(response) = chosen.map(|r| spec.deref(r)) else {
        return Ok(());
    };
    headers(spec, response, message)?;
    match options.validate_body {
        true => body::content(spec, response.get("content"), message),
        false => Ok(()),
    }
}

/// Each declared header: present when `required`, and matching its schema
/// when present. `Content-Type` is not described by a header definition
/// (OpenAPI 3.0, Response Object).
fn headers(spec: &Spec, response: &Value, message: &Message) -> Result<(), String> {
    let Some(declared) = response.get("headers").and_then(Value::as_object) else {
        return Ok(());
    };
    let validator = Validator::new(spec);
    for (name, header) in declared {
        if name.eq_ignore_ascii_case("content-type") {
            continue;
        }
        let header = spec.deref(header);
        let values: Vec<String> = message
            .headers
            .get_all(name)
            .into_iter()
            .map(str::to_string)
            .collect();
        let required = header.get("required").and_then(Value::as_bool) == Some(true);
        match (values.is_empty(), header.get("schema")) {
            (true, _) if required => {
                return Err(format!(
                    "Header '{name}' is required but not found in the response."
                ))
            }
            (false, Some(schema)) => {
                let value = coerce::value(spec, schema, &values, "simple", false);
                validator.validate(schema, &value, &format!("response header '{name}'"))?;
            }
            _ => {}
        }
    }
    Ok(())
}
