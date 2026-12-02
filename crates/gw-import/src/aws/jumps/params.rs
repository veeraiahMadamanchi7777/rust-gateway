//! An integration's `requestParameters` (other than the path, which the
//! reader made part of the URL) as one AssignMessage on the request: the
//! REST form (`integration.request.header.X: method.request.header.Y`)
//! and the HTTP API form (`overwrite:header.X: $request.header.Y`).

use crate::prelude::*;
use serde_json::Value;

/// What to do with one header or query parameter.
struct Change {
    /// `Set`, `Add` or `Remove`.
    action: &'static str,
    /// `Headers/Header` or `QueryParams/QueryParam`.
    element: &'static str,
    name: String,
    value: String,
}

/// A source value as an Apigee message template.
fn value(source: &str) -> Result<String, Skip> {
    let source = source.trim();
    let quoted = source.len() >= 2 && source.starts_with('\'') && source.ends_with('\'');
    if quoted {
        return Ok(source[1..source.len() - 1].to_string());
    }
    let plain = source.trim_start_matches('$');
    let header = ["method.request.header.", "request.header."];
    let query = ["method.request.querystring.", "request.querystring."];
    if let Some(name) = header.iter().find_map(|p| plain.strip_prefix(p)) {
        return Ok(format!("{{request.header.{name}}}"));
    }
    if let Some(name) = query.iter().find_map(|p| plain.strip_prefix(p)) {
        return Ok(format!("{{request.queryparam.{name}}}"));
    }
    match plain {
        "context.requestId" => Ok("{messageid}".into()),
        _ if !source.starts_with('$') && !source.contains('.') => Ok(source.to_string()),
        _ => Err(Skip::because(format!(
            "the parameter source `{source}` is not translated"
        ))),
    }
}

/// The target of one mapping: action, element and name.
fn target(key: &str) -> Option<(&'static str, &'static str, String)> {
    let (action, rest) = match key.split_once(':') {
        Some(("append", rest)) => ("Add", rest),
        Some(("overwrite", rest)) => ("Set", rest),
        Some(("remove", rest)) => ("Remove", rest),
        Some(_) => return None,
        None => ("Set", key.strip_prefix("integration.request.")?),
    };
    let (kind, name) = rest.split_once('.')?;
    let element = match kind {
        "header" => "Headers/Header",
        "querystring" => "QueryParams/QueryParam",
        _ => return None,
    };
    Some((action, element, name.to_string()))
}

fn change(key: &str, source: &Value) -> Result<Change, Skip> {
    let unknown = || Skip::because(format!("the request parameter `{key}` is not translated"));
    let (action, element, name) = target(key).ok_or_else(unknown)?;
    let value = match action {
        "Remove" => String::new(),
        _ => value(source.as_str().ok_or_else(unknown)?)?,
    };
    Ok(Change {
        action,
        element,
        name,
        value,
    })
}

/// The request parameter mappings, as one AssignMessage on the request.
pub fn request(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let params = cfg.value("requestParameters").unwrap_or_default();
    let changes = params.as_object().into_iter().flatten();
    let changes: Vec<Change> = changes
        .map(|(k, v)| change(k, v))
        .collect::<Result<_, _>>()?;
    if changes.is_empty() {
        return Ok(());
    }
    out.policy(Stage::Request, "AssignMessage", |p| {
        for each in &changes {
            let node = p.path(&format!("{}/{}", each.action, each.element));
            node.attr("name", &each.name);
            if each.action != "Remove" {
                node.text(&each.value);
            }
        }
        p.child("IgnoreUnresolvedVariables").text("true");
        let to = p.child("AssignTo");
        to.attr("createNew", "false").attr("transport", "http");
        to.attr("type", "request");
    });
    Ok(())
}

/// A backend verb other than the method's (`httpMethod`).
pub fn verb(cfg: &mut Fields, out: &mut Out) {
    let Some(verb) = cfg.string("httpMethod") else {
        return;
    };
    out.policy(Stage::Request, "AssignMessage", |p| {
        p.path("Set/Verb").text(verb);
        p.child("IgnoreUnresolvedVariables").text("false");
        let to = p.child("AssignTo");
        to.attr("createNew", "false").attr("transport", "http");
        to.attr("type", "request");
    });
}
