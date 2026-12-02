//! What an `aws` or `aws_proxy` integration calls: a Lambda function
//! (`arn:aws:apigateway:<region>:lambda:path/2015-03-31/functions/<arn>/invocations`,
//! or a function ARN as HTTP APIs take it) or another AWS service
//! (`arn:aws:apigateway:<region>:sqs:path/...`, or an HTTP API's
//! `integrationSubtype` such as `SQS-SendMessage`). In a template the URI
//! is often a `Fn::Sub` of the function's `Arn` attribute: the function is
//! then named by its logical id.

use super::intrinsic;
use serde_json::{Map, Value};

/// The AWS target of an integration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// A Lambda function: its name, logical id or ARN, as the URI gives.
    Lambda(String),
    /// An AWS service and the action or path the integration uses.
    Service(String, String),
    /// A URI the kit cannot read: what builds it.
    Unknown(String),
}

const INVOKE: &str = ":lambda:path/2015-03-31/functions/";

/// `${Name.Arn}`, `${Name}` (with the variable of a `Fn::Sub` list) or
/// `arn:...:function:name[:alias]` as the function's name.
fn function_name(arn: &str, uri: &Value) -> String {
    let arn = arn.split(":function:").nth(1).unwrap_or(arn);
    let name = arn.split(':').next().unwrap_or(arn);
    let Some(inner) = name.strip_prefix("${").and_then(|n| n.strip_suffix('}')) else {
        return name.to_string();
    };
    if let Some(resource) = inner.strip_suffix(".Arn") {
        return resource.to_string();
    }
    let variable = &uri["Fn::Sub"][1][inner];
    let found = variable["Fn::GetAtt"][0].as_str();
    let found = found.or_else(|| variable["Ref"].as_str());
    found.unwrap_or(inner).to_string()
}

/// The service and the rest of an `arn:aws:apigateway` service URI.
fn service(text: &str) -> Option<Target> {
    let rest = text.split(":apigateway:").nth(1)?;
    let mut parts = rest.splitn(3, ':');
    let (_region, service, path) = (parts.next()?, parts.next()?, parts.next()?);
    let action = match path.split_once('/') {
        Some(("action", action)) => action.split(['&', '?']).next().unwrap_or(action),
        _ => "path",
    };
    Some(Target::Service(service.to_string(), action.to_string()))
}

fn subtype(config: &Map<String, Value>) -> Option<Target> {
    let subtype = config.get("integrationSubtype")?.as_str()?;
    let (service, action) = subtype.split_once('-').unwrap_or((subtype, ""));
    Some(Target::Service(service.to_lowercase(), action.to_string()))
}

/// What the integration calls, from its `uri` and `integrationSubtype`.
pub fn of(config: &Map<String, Value>) -> Target {
    if let Some(found) = subtype(config) {
        return found;
    }
    let uri = config.get("uri").cloned().unwrap_or_default();
    let text = uri.as_str().or_else(|| intrinsic::sub_text(&uri));
    let Some(text) = text else {
        return Target::Unknown(match uri.is_null() {
            true => "it has no `uri`".into(),
            false => format!("its URI is built by {}", intrinsic::describe(&uri)),
        });
    };
    if let Some(arn) = text.split(INVOKE).nth(1) {
        let arn = arn.strip_suffix("/invocations").unwrap_or(arn);
        return Target::Lambda(function_name(arn, &uri));
    }
    if text.contains(":lambda:") && text.contains(":function:") {
        return Target::Lambda(function_name(text, &uri));
    }
    service(text).unwrap_or_else(|| Target::Unknown(format!("its URI is `{text}`")))
}
