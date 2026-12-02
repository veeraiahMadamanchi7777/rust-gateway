//! A gateway response to an AssignMessage in the proxy's DefaultFaultRule,
//! run when the fault that stands for its type happened (the reader gives
//! the condition): its status, its headers and its body. The few context
//! variables a body template commonly uses are translated; any other VTL
//! is not.

use super::templates::quoted;
use crate::prelude::*;
use serde_json::Value;

/// AWS's `$context` variables as `@...#` payload variables.
const VARIABLES: [(&str, &str); 3] = [
    ("$context.error.messageString", "\"@error.message#\""),
    ("$context.error.message", "@error.message#"),
    ("$context.requestId", "@messageid#"),
];

fn body(cfg: &mut Fields, out: &mut Out) -> Result<Option<(String, String)>, Skip> {
    let templates = cfg.value("responseTemplates").unwrap_or_default();
    let Some((content_type, text)) = templates.as_object().and_then(|t| t.iter().next()) else {
        return Ok(None);
    };
    let original = text.as_str().unwrap_or_default();
    let mut text = original.to_string();
    for (aws, apigee) in VARIABLES {
        text = text.replace(aws, apigee);
    }
    if text.contains('$') || text.contains("#set") || text.contains("#if") {
        let shown = quoted(original);
        return Err(Skip::because(format!("the response template is VTL code: {shown}")));
    }
    if text.contains("@error.message#") {
        out.approximated("the error message is the gateway's, not AWS's wording");
    }
    Ok(Some((content_type.clone(), text)))
}

fn headers(cfg: &mut Fields) -> Result<Vec<(String, String)>, Skip> {
    let params = cfg.value("responseParameters").unwrap_or_default();
    let mut found = Vec::new();
    for (key, source) in params.as_object().into_iter().flatten() {
        let refuse = || Skip::because(format!("the response parameter `{key}`"));
        let name = key.strip_prefix("gatewayresponse.header.").ok_or_else(refuse)?;
        let text = source.as_str().unwrap_or_default().trim();
        let value = match text.strip_prefix("method.request.header.") {
            Some(header) => format!("{{request.header.{header}}}"),
            None => text.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')).ok_or_else(refuse)?.to_string(),
        };
        found.push((name.to_string(), value));
    }
    Ok(found)
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.covered(&["defaultResponse"]);
    for difference in cfg.strings("differences").unwrap_or_default() {
        out.approximated(difference);
    }
    let condition = cfg.string("condition").ok_or(Skip::because("no condition"))?;
    let status = cfg.value("statusCode").map(|v| match v {
        Value::String(text) => text,
        other => other.to_string(),
    });
    let headers = headers(cfg)?;
    let body = body(cfg, out)?;
    out.policy_if(Stage::Fault, "AssignMessage", condition, |p| {
        if let Some(status) = status {
            p.path("Set/StatusCode").text(status);
        }
        for (name, value) in &headers {
            p.path("Set/Headers/Header").attr("name", name).text(value);
        }
        if let Some((content_type, text)) = &body {
            let payload = p.path("Set/Payload");
            payload.attr("contentType", content_type).attr("variablePrefix", "@");
            payload.attr("variableSuffix", "#").text(text);
        }
        p.child("IgnoreUnresolvedVariables").text("true");
        let to = p.child("AssignTo");
        to.attr("createNew", "false").attr("transport", "http");
        to.attr("type", "response");
    });
    Ok(())
}
