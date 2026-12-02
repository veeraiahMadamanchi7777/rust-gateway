//! A method's `x-amazon-apigateway-integration`: where its calls go (the
//! route's destination, decided here) and the rest of its configuration,
//! which the integration's jump translates.

use super::pattern::as_uri_path;
use crate::model::Destination;
use serde_json::{Map, Value};

/// An integration, read: the jump to run on what is left of it.
pub struct Read {
    pub destination: Destination,
    /// The integration type, lower case: the jump's name.
    pub kind: String,
    /// The configuration the jump reads (what routing did not use).
    pub config: Value,
}

const SIGV4: &str = "which needs AWS Signature Version 4 on outbound calls (plan item G3); \
                     put a Lambda function URL or a load balancer in front and use an HTTP \
                     integration, or wait for G3";

fn refused(kind: &str, config: &Map<String, Value>) -> Option<String> {
    let vpc = config.get("connectionType").and_then(Value::as_str) == Some("VPC_LINK");
    match kind {
        "aws_proxy" => Some(format!(
            "its `aws_proxy` integration invokes AWS Lambda, {SIGV4}"
        )),
        "aws" => Some(format!(
            "its `aws` integration calls an AWS service, {SIGV4}"
        )),
        "http" | "http_proxy" if vpc => Some(
            "its integration goes through a VPC link (a private integration): infrastructure \
             outside the gateway; give the backend an address the gateway can reach"
                .into(),
        ),
        "http" | "http_proxy" | "mock" => None,
        other => Some(format!("the integration type `{other}` is not known")),
    }
}

/// The URI with its path parameters named as the method names them:
/// `integration.request.path.x` mapped from `method.request.path.y`
/// turns `{x}` into `{y}`. The mappings used are removed.
fn renamed(uri: &str, config: &mut Map<String, Value>) -> String {
    let mut uri = uri.to_string();
    let Some(Value::Object(params)) = config.get_mut("requestParameters") else {
        return uri;
    };
    let paths: Vec<String> = params
        .keys()
        .filter(|k| k.starts_with("integration.request.path."))
        .cloned()
        .collect();
    for key in paths {
        let from = params[&key].as_str().unwrap_or_default().to_string();
        let Some(source) = from.strip_prefix("method.request.path.") else {
            continue;
        };
        let target = &key["integration.request.path.".len()..];
        uri = uri.replace(&format!("{{{target}}}"), &format!("{{{source}}}"));
        params.remove(&key);
    }
    if params.is_empty() {
        config.remove("requestParameters");
    }
    uri
}

/// The URL the path after the base path is appended to: the URI less
/// the resource path it ends with.
fn prefix(uri: &str, resource: &str) -> Result<String, String> {
    if resource == "/$default" || resource == "/" {
        return Ok(uri.trim_end_matches('/').to_string());
    }
    let path = as_uri_path(resource);
    match uri.strip_suffix(&path) {
        Some(prefix) if prefix.contains("://") => Ok(prefix.to_string()),
        _ => Err(format!(
            "the integration URI `{uri}` does not end with the resource path `{path}`; \
             a rewritten path is not translated yet"
        )),
    }
}

fn http_destination(config: &mut Map<String, Value>, resource: &str) -> Result<String, String> {
    let uri = config
        .remove("uri")
        .and_then(|u| u.as_str().map(str::to_string));
    let uri = uri.ok_or("its integration has no `uri`")?;
    if uri.contains("${stageVariables.") {
        return Err(format!(
            "the URI `{uri}` uses stage variables, not translated yet"
        ));
    }
    prefix(&renamed(&uri, config), resource)
}

/// Read the integration of the method `verb` on `resource`; the reason
/// when it cannot be translated.
pub fn read(resource: &str, verb: &str, integration: &Value) -> Result<Read, String> {
    let mut config = integration.as_object().cloned().unwrap_or_default();
    let kind = config
        .remove("type")
        .and_then(|t| t.as_str().map(str::to_lowercase));
    let kind = kind.ok_or("its integration has no `type`")?;
    if let Some(reason) = refused(&kind, &config) {
        return Err(reason);
    }
    let destination = match kind.as_str() {
        "mock" => Destination::Answered,
        _ => Destination::Url(http_destination(&mut config, resource)?),
    };
    let method = config.get("httpMethod").and_then(Value::as_str);
    if method.is_some_and(|m| m == "ANY" || m.eq_ignore_ascii_case(verb)) {
        config.remove("httpMethod");
    }
    if config.get("connectionType").and_then(Value::as_str) == Some("INTERNET") {
        config.remove("connectionType");
    }
    Ok(Read {
        destination,
        kind,
        config: Value::Object(config),
    })
}
