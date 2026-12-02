//! Integration responses: the status AWS chooses, the method response
//! headers they set, and their mapping templates (pass-through only).

use super::templates::passthrough_only;
use crate::prelude::*;
use serde_json::Value;

/// `method.response.header.X: 'value'` or `integration.response.header.Y`.
pub fn headers(response: &mut Fields) -> Result<Vec<(String, String)>, Skip> {
    let params = response.value("responseParameters").unwrap_or_default();
    let mut found = Vec::new();
    for (key, source) in params.as_object().into_iter().flatten() {
        let unknown = || Skip::because(format!("the response parameter `{key}` is not translated"));
        let name = key
            .strip_prefix("method.response.header.")
            .ok_or_else(unknown)?;
        let source = source.as_str().unwrap_or_default().trim();
        let value = match source.strip_prefix("integration.response.header.") {
            Some(header) => format!("{{response.header.{header}}}"),
            None if source.len() >= 2 && source.starts_with('\'') && source.ends_with('\'') => {
                source[1..source.len() - 1].to_string()
            }
            None => return Err(unknown()),
        };
        found.push((name.to_string(), value));
    }
    Ok(found)
}

/// An AssignMessage on the response: status (if any), headers, payload.
pub fn assign(
    out: &mut Out,
    status: Option<&str>,
    headers: &[(String, String)],
    body: Option<(&str, &str)>,
) {
    out.policy(Stage::Response, "AssignMessage", |p| {
        if let Some(status) = status {
            p.path("Set/StatusCode").text(status);
        }
        for (name, value) in headers {
            p.path("Set/Headers/Header").attr("name", name).text(value);
        }
        if let Some((content_type, text)) = body {
            let payload = p.path("Set/Payload");
            payload.attr("contentType", content_type);
            payload
                .attr("variablePrefix", "@")
                .attr("variableSuffix", "#");
            payload.text(text);
        }
        p.child("IgnoreUnresolvedVariables").text("true");
        let to = p.child("AssignTo");
        to.attr("createNew", "false").attr("transport", "http");
        to.attr("type", "response");
    });
}

/// The integration responses of an `http` integration: headers they
/// map are set; the status they choose is reported.
pub fn http(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let responses = cfg.value("responses").unwrap_or_default();
    let (mut statuses, mut all) = (Vec::new(), Vec::new());
    for (pattern, response) in responses.as_object().into_iter().flatten() {
        let mut fields = Fields::new(response);
        let status = fields.string("statusCode").unwrap_or("200".into());
        statuses.push(format!("`{pattern}` {status}"));
        let templates = fields.value("responseTemplates").unwrap_or(Value::Null);
        passthrough_only(&templates, "response")?;
        all.extend(headers(&mut fields)?);
        fields
            .unread_notes()
            .into_iter()
            .for_each(|n| out.approximated(n));
    }
    if !statuses.is_empty() {
        out.approximated(format!(
            "AWS answers with the status of the integration response that matches ({}), \
             whatever the backend's status; the gateway passes the backend's status on",
            statuses.join(", ")
        ));
    }
    if !all.is_empty() {
        assign(out, None, &all, None);
    }
    Ok(())
}
