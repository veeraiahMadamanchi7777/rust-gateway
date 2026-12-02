//! A Lambda proxy integration invoked through Lambda's Invoke API: the
//! reader made the route's target the function's invocation URL, signed,
//! with the steps that build the event and read the result
//! (`lambda_target.rs`). Here: what differs per method, as the `lambda.*`
//! variables those steps read, and the encrypted key value map
//! `aws-credentials` with empty entries, for the configuration.

use super::super::lambda_report::{ENTRIES, KVM};
use crate::emit::config::Record;
use crate::node::leaf;
use crate::prelude::*;
use serde_json::Value;

const SHAPES: &str = "the event is built by a JavaScript step from the request: \
                      `requestContext.authorizer`, `accountId`, `resourceId` and the caller's \
                      identity beyond its address and user agent are not sent, and bodies are \
                      sent as text (`isBase64Encoded` is false); the function's result is read \
                      as API Gateway reads it, but several values of one header (several \
                      cookies too) reach the client as one header line, joined with `, `, and \
                      a base64 body is decoded as UTF-8 text";

const ERRORS: &str = "an error of the Invoke API itself (throttling, a missing permission, an \
                      unknown function) is answered 502 `{\"message\": \"Internal server \
                      error\"}`, as a malformed result or a function error is";

/// `GET /orders/{id}`, `ANY /orders`, or `$default`.
fn route_key(resource: &str, verb: &str) -> String {
    match resource.trim_start_matches('/') {
        "$default" => "$default".into(),
        _ => format!("{verb} {resource}"),
    }
}

pub fn jump(cfg: &mut Fields, out: &mut Out, invoke: Value) -> Result<(), Skip> {
    let version = cfg.value("payloadFormatVersion");
    let http_api = version.is_some();
    let version = version.map(|v| v.as_str().map_or(v.to_string(), str::to_string));
    let text = |name: &str| invoke[name].as_str().unwrap_or_default().to_string();
    let resource = text("resource");
    let variables = [
        ("payloadVersion", version.unwrap_or_else(|| "1.0".into())),
        ("resource", resource.clone()),
        ("routeKey", route_key(&resource, &text("verb"))),
        ("stage", text("stage")),
        ("apiId", text("apiId")),
        ("httpApi", http_api.to_string()),
        ("stageVariables", invoke["stageVariables"].to_string()),
    ];
    out.policy(Stage::Request, "AssignMessage", |p| {
        for (name, value) in &variables {
            let variable = p.child("AssignVariable");
            variable.push(leaf("Name", format!("lambda.{name}")));
            variable.push(leaf("Value", value));
        }
    });
    let entries = ENTRIES.iter().map(|e| (e.to_string(), String::new()));
    out.config(Record::Kvm(KVM.into(), entries.collect()));
    out.approximated(SHAPES);
    out.approximated(ERRORS);
    Ok(())
}
