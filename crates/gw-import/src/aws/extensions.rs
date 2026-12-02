//! The API-wide `x-amazon-apigateway-*` extensions: CORS and gateway
//! responses become plugins of the API; request validators and resource
//! policies are reported as not translated yet.

use super::{cors, gateway_responses, Reading};
use crate::fields::Fields;
use crate::report::Entry;

const VALIDATORS: &str = "x-amazon-apigateway-request-validators";

/// Read the extensions of the API `api` from the export's fields.
pub fn read(api: &str, fields: &mut Fields, cx: &mut Reading) {
    if let Some(config) = fields.value("x-amazon-apigateway-cors") {
        cx.export.plugins.push(cors::api_plugin(api, config));
    }
    let responses = fields.value("x-amazon-apigateway-gateway-responses");
    let responses = responses.unwrap_or_default();
    let found = gateway_responses::plugins(api, &responses, &mut cx.report);
    cx.export.plugins.extend(found);
    fields.covered(&["x-amazon-apigateway-request-validator"]);
    let validators = fields.value(VALIDATORS).unwrap_or_default();
    for name in validators.as_object().into_iter().flatten().map(|(k, _)| k) {
        let label = format!("request validator `{name}` (API `{api}`)");
        let reason = "waiting for OASValidation (plan item G1): requests are not validated";
        cx.report.add(Entry::not_translated(label, reason));
    }
    if fields.value("x-amazon-apigateway-policy").is_some() {
        let label = format!("resource policy (API `{api}`)");
        let reason = "not translated yet (plan K2b: AccessControl for source IP conditions)";
        cx.report.add(Entry::not_translated(label, reason));
    }
}
