//! How a refusal becomes a fault. With `<GenerateResponse>` the fault
//! carries the error response Apigee documents
//! (`{"ErrorCode": ..., "Error": ...}`, or `error` and
//! `error_description` with `RFCCompliantRequestResponse`); in every
//! case the `oauthV2.<policy>.fault.*` variables say what went wrong.

use super::config::OAuthConfig;
use super::faults::Refusal;
use crate::security::faults::FAMILY;
use gw_core::{Fault, Message, MessageContext};
use serde_json::json;

/// The headers RFC 6749 asks for on responses of the token endpoint.
pub fn no_store(message: &mut Message) {
    message.headers.set("Cache-Control", "no-store");
    message.headers.set("Pragma", "no-cache");
}

fn body(refusal: &Refusal, message: &str, rfc: bool) -> serde_json::Value {
    if !rfc {
        return json!({"ErrorCode": refusal.error_code, "Error": message});
    }
    let derived = match refusal.error_code {
        "invalid_client" => "invalid_client",
        _ if message.starts_with("Unsupported grant type") => "unsupported_grant_type",
        _ => "invalid_request",
    };
    let (error, description) = refusal.rfc.copied().unwrap_or((derived, message));
    json!({"error": error, "error_description": description})
}

impl Refusal {
    /// The fault of a token or code operation.
    pub fn into_fault(self, ctx: &mut MessageContext, config: &OAuthConfig) -> Fault {
        let respond = config.generate_response;
        let mut fault = self.plain_fault(ctx, &config.name);
        if respond {
            let mut response = Message::response(self.spec.status);
            response.headers.set("Content-Type", "application/json");
            if config.rfc() {
                no_store(&mut response);
            }
            let body = body(&self, &fault.message, config.rfc());
            response.body = body.to_string().into_bytes();
            fault.response = Some(Box::new(response));
        }
        fault
    }

    /// The fault of an operation that never writes its own response.
    pub fn plain_fault(&self, ctx: &mut MessageContext, policy: &str) -> Fault {
        let mut fault = self.spec.fail(ctx, FAMILY, policy, &[&self.cause]);
        if fault.message.is_empty() {
            fault.message = self.cause.clone();
        }
        ctx.set(&format!("{FAMILY}.{policy}.fault.name"), self.spec.name);
        let cause = format!("{FAMILY}.{policy}.fault.cause");
        ctx.set(&cause, fault.message.as_str());
        fault
    }
}
