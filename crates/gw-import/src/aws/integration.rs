//! A method's `x-amazon-apigateway-integration`: where its calls go (the
//! route's destination, decided here) and the rest of its configuration,
//! which the integration's jump translates.

use super::aws_target::Target;
use super::lambda::{self, Invoked};
use super::server::ApiSeen;
use super::Reading;
use crate::model::{AwsSigning, Destination};
use serde_json::{Map, Value};

/// An integration, read: the jump to run on what is left of it.
pub struct Read {
    pub destination: Destination,
    /// The integration type, lower case: the jump's name.
    pub kind: String,
    /// The configuration the jump reads (what routing did not use).
    pub config: Value,
    /// How the destination differs from AWS's.
    pub notes: Vec<String>,
    /// The Lambda function a signed call invokes.
    pub invoked: Option<Invoked>,
}

impl Read {
    /// The signature the route's calls need.
    pub fn signing(&self) -> Option<AwsSigning> {
        self.invoked.as_ref().map(lambda::signing)
    }
}

const CUSTOM: &str = "a Lambda custom integration (`aws`) maps the request and response with \
                      VTL templates, which the kit does not translate: change it to a proxy \
                      integration (`aws_proxy`)";

const SERVICE: &str = "an AWS service integration of type `aws` is not translated: AWS maps \
                       its request and response with VTL templates, which the kit does not \
                       translate";

/// What an `aws` integration calls, for the report.
fn aws_call(kind: &str, config: &Map<String, Value>) -> String {
    match super::aws_target::of(kind, config) {
        Target::Lambda(name) => format!("{CUSTOM} (it invokes `{name}`)"),
        Target::Service(service, action) => {
            format!("{SERVICE} (it calls `{service}`, `{action}`)")
        }
        Target::Unknown(what) => format!("{SERVICE} ({what})"),
    }
}

fn refused(kind: &str, config: &Map<String, Value>) -> Option<String> {
    let vpc = config.get("connectionType").and_then(Value::as_str) == Some("VPC_LINK");
    match kind {
        "aws" => Some(aws_call(kind, config)),
        "aws_proxy" => Some(match super::aws_target::of(kind, config) {
            Target::Service(service, action) => format!(
                "an HTTP API service integration (`{service}`, `{action}`) is not translated"
            ),
            _ => "its `aws_proxy` integration is not translated".into(),
        }),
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

fn http_destination(
    config: &mut Map<String, Value>,
    resource: &str,
    api: &ApiSeen,
) -> Result<(Destination, Vec<String>), String> {
    let uri = config.remove("uri").ok_or("its integration has no `uri`")?;
    let Some(uri) = uri.as_str().map(str::to_string) else {
        let how = super::intrinsic::describe(&uri);
        return Err(format!(
            "its URI is built by {how}; give the resolved value"
        ));
    };
    let (uri, mut notes) = super::stage_vars::resolve(&uri, api)?;
    let (destination, more) = super::uri::destination(&renamed(&uri, config), resource)?;
    notes.extend(more);
    Ok((destination, notes))
}

/// Why a method has no integration: SAM adds it to a template's
/// definition from a function's events; an export without
/// `extensions=integrations` leaves it out.
pub fn missing(template: bool) -> &'static str {
    match template {
        true => {
            "it has no `x-amazon-apigateway-integration` (SAM adds one from a function's \
             events when the stack is deployed: import the processed template)"
        }
        false => {
            "it has no `x-amazon-apigateway-integration` (export with \
             `extensions=integrations`)"
        }
    }
}

/// Read the integration of the method `verb` on `resource`; the reason
/// when it cannot be translated.
pub fn read(
    (resource, verb): (&str, &str),
    integration: &Value,
    api: &ApiSeen,
    cx: &Reading,
) -> Result<Read, String> {
    let mut config = integration.as_object().cloned().unwrap_or_default();
    let kind = config
        .remove("type")
        .and_then(|t| t.as_str().map(str::to_lowercase));
    let kind = kind.ok_or("its integration has no `type`")?;
    if kind == "aws_proxy" && !config.contains_key("integrationSubtype") {
        return lambda::read(config, (resource, verb), api, cx);
    }
    if let Some(reason) = refused(&kind, &config) {
        return Err(reason);
    }
    let (destination, notes) = match kind.as_str() {
        "mock" => (Destination::Answered, Vec::new()),
        _ => http_destination(&mut config, resource, api)?,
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
        notes,
        kind,
        config: Value::Object(config),
        invoked: None,
    })
}
