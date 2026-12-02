//! `x-amazon-apigateway-gateway-responses`: each response type the
//! gateway has an equivalent error for becomes a `gateway-response`
//! plugin of the API, with the condition on the fault that stands for
//! it. Errors the backend answered (`ErrorResponseCode`) are never
//! changed, as AWS passes an integration's own errors through. A
//! DEFAULT_4XX or DEFAULT_5XX applies only where no specific type does.

use crate::model::{Plugin, Scope};
use crate::report::{Entry, Report};
use serde_json::{json, Value};

/// The condition and AWS's default status of a specific response type.
fn specific(kind: &str) -> Option<(&'static str, &'static str)> {
    Some(match kind {
        "UNAUTHORIZED" => ("error.status.code = 401", "401"),
        "ACCESS_DENIED" => ("error.status.code = 403", "403"),
        "MISSING_AUTHENTICATION_TOKEN" => ("error.status.code = 404", "403"),
        "RESOURCE_NOT_FOUND" => ("error.status.code = 404", "404"),
        "THROTTLED" => ("fault.name = \"SpikeArrestViolation\"", "429"),
        "QUOTA_EXCEEDED" => ("fault.name = \"QuotaViolation\"", "429"),
        "INVALID_API_KEY" => ("fault.name = \"InvalidApiKey\"", "403"),
        "BAD_REQUEST_BODY" | "BAD_REQUEST_PARAMETERS" => (VALIDATION, "400"),
        _ => return None,
    })
}

fn default_range(kind: &str) -> Option<&'static str> {
    match kind {
        "DEFAULT_4XX" => Some("error.status.code >= 400 and error.status.code < 500"),
        "DEFAULT_5XX" => Some("error.status.code >= 500"),
        _ => None,
    }
}

/// Any failure of a request validator's OASValidation step.
const VALIDATION: &str = "fault.subcategory = \"OASValidationFailure\"";

const EITHER: &str = "the gateway does not tell a body failure from a parameter failure: \
                      BAD_REQUEST_BODY and BAD_REQUEST_PARAMETERS both answer any failure of \
                      the request validator";

const NOT_BACKEND: &str = "fault.name != \"ErrorResponseCode\"";

fn plugin(api: &str, kind: &str, response: &Value, condition: String) -> Plugin {
    let mut config = match response {
        Value::Object(_) => response.clone(),
        _ => json!({}),
    };
    config["condition"] = json!(format!("({condition}) and {NOT_BACKEND}"));
    if kind.starts_with("BAD_REQUEST_") {
        config["differences"] = json!([EITHER]);
    }
    if let Some((_, status)) = specific(kind) {
        if config.get("statusCode").is_none() {
            config["statusCode"] = json!(status);
        }
    }
    Plugin {
        name: "gateway-response".into(),
        scope: Scope::Api(api.to_string()),
        consumer: None,
        config,
        order: 0,
        label: format!("gateway response `{kind}` (API `{api}`)"),
    }
}

/// The plugins of the API's gateway responses, defaults first so that a
/// specific type's answer is the last word; the types with no
/// equivalent are reported.
pub fn plugins(api: &str, responses: &Value, report: &mut Report) -> Vec<Plugin> {
    let all = responses.as_object().cloned().unwrap_or_default();
    let specifics: Vec<&'static str> = all
        .keys()
        .filter_map(|k| specific(k))
        .map(|s| s.0)
        .collect();
    let mut found = Vec::new();
    for (kind, response) in &all {
        if let Some(range) = default_range(kind) {
            let exclude = specifics.iter().map(|c| format!(" and not ({c})"));
            let condition = format!("({range}){}", exclude.collect::<String>());
            found.insert(0, plugin(api, kind, response, condition));
        } else if let Some((condition, _)) = specific(kind) {
            found.push(plugin(api, kind, response, condition.to_string()));
        } else {
            let label = format!("gateway response `{kind}` (API `{api}`)");
            let reason = "the gateway raises no error that stands for this response type";
            report.add(Entry::not_translated(label, reason));
        }
    }
    found
}
