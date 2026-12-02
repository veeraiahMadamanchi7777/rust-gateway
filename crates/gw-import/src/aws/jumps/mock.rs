//! A `mock` integration: no backend; the request template's
//! `statusCode` chooses the integration response, whose status, headers
//! and body answer the call. Templates that compute anything are VTL
//! code and are not translated.

use super::responses::{assign, headers};
use super::templates::quoted;
use crate::prelude::*;
use serde_json::Value;

/// The `statusCode` the request template asks for (200 without one).
fn status(cfg: &mut Fields) -> Result<i64, Skip> {
    let templates = cfg.value("requestTemplates").unwrap_or_default();
    let Some((_, template)) = templates.as_object().and_then(|t| t.iter().next()) else {
        return Ok(200);
    };
    let text = template.as_str().unwrap_or_default();
    let parsed: Option<Value> = serde_json::from_str(text).ok();
    let code = parsed.as_ref().and_then(|v| v["statusCode"].as_i64());
    code.ok_or_else(|| {
        Skip::because(format!(
            "the mock's request template is VTL code, not translated: {}",
            quoted(text)
        ))
    })
}

/// The integration response for `code`: the one of that status, else
/// `default`.
fn chosen(responses: &Value, code: i64) -> Option<Value> {
    let all = responses.as_object()?;
    let wanted = code.to_string();
    let same = |r: &&Value| r["statusCode"].as_str() == Some(wanted.as_str());
    let found = all.get(&wanted).or_else(|| all.values().find(same));
    found.or_else(|| all.get("default")).cloned()
}

/// The response body: the first template, which must be plain text.
fn body(response: &mut Fields) -> Result<Option<(String, String)>, Skip> {
    let templates = response.value("responseTemplates").unwrap_or_default();
    let Some((content_type, text)) = templates.as_object().and_then(|t| t.iter().next()) else {
        return Ok(None);
    };
    let text = text.as_str().unwrap_or_default().to_string();
    if text.contains('$') || text.contains('#') {
        let shown = quoted(&text);
        let reason = format!("the mock's response template is VTL code, not translated: {shown}");
        return Err(Skip::because(reason));
    }
    Ok(Some((content_type.clone(), text)))
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.defaults(&[("passthroughBehavior", "when_no_match")]);
    cfg.defaults(&[("timeoutInMillis", "29000"), ("cacheKeyParameters", "[]")]);
    cfg.covered(&["cacheNamespace"]);
    let code = status(cfg)?;
    let responses = cfg.value("responses").unwrap_or_default();
    let found = chosen(&responses, code).unwrap_or_default();
    let mut response = Fields::new(&found);
    let status = response.string("statusCode").unwrap_or(code.to_string());
    let headers = headers(&mut response)?;
    let body = body(&mut response)?;
    let body = body.as_ref().map(|(t, b)| (t.as_str(), b.as_str()));
    assign(out, Some(&status), &headers, body);
    Ok(())
}
