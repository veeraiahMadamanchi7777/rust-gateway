//! Fault catalog of the OAuthV2 policy, and how a refusal becomes a
//! fault: with `<GenerateResponse>` the fault carries the error response
//! Apigee documents (`{"ErrorCode": ..., "Error": ...}`); without it the
//! `oauthV2.<policy>.fault.*` variables describe what went wrong.

use crate::security::faults::FAMILY;
use gw_core::{Fault, Message, MessageContext};
use gw_kit::FaultSpec;
use serde_json::json;

gw_kit::fault_catalog! { "steps.oauth.v2" =>
    ACCESS_TOKEN_EXPIRED: access_token_expired, 401, "Access Token expired";
    ACCESS_TOKEN_NOT_APPROVED: access_token_not_approved, 401, "Access Token not approved";
    APIPRODUCT_DOESNOT_EXIST: apiproduct_doesnot_exist, 401, "The API product does not exist for the access token";
    FAILED_TO_RESOLVE_ACCESS_TOKEN: FailedToResolveAccessToken, 500, "Failed to resolve access token variable {0}";
    FAILED_TO_RESOLVE_CLIENT_ID: FailedToResolveClientId, 500, "Failed to resolve client id variable {0}";
    FAILED_TO_RESOLVE_REFRESH_TOKEN: FailedToResolveRefreshToken, 500, "Failed to resolve refresh token variable {0}";
    INSUFFICIENT_SCOPE: InsufficientScope, 403, "Required scope(s): {0}";
    INVALID_CLIENT: invalid_client, 401, "{0}";
    INVALID_CLIENT_IDENTIFIER: InvalidClientIdentifier, 500, "{0}";
    INVALID_REQUEST: InvalidRequest, 400, "{0}";
    INVALID_ACCESS_TOKEN: InvalidAccessToken, 401, "Invalid access token";
    NO_PRODUCT_MATCH: InvalidAPICallAsNoApiProductMatchFound, 401, "Invalid API call as no apiproduct match found";
    UNSUPPORTED_GRANT_TYPE: UnSupportedGrantType, 500, "Unsupported grant type : {0}";
}

gw_kit::fault_catalog! { "keymanagement.service" =>
    UNKNOWN_ACCESS_TOKEN: invalid_access_token, 401, "Invalid Access Token";
    INVALID_REFRESH_TOKEN: invalid_refresh_token, 401, "Invalid Refresh Token";
    REFRESH_TOKEN_EXPIRED: refresh_token_expired, 401, "Refresh Token expired";
}

/// Why a request was refused, before it is tied to a policy.
pub struct Refusal {
    pub spec: FaultSpec,
    /// Fills the fault message and is the `Error` of an error response.
    pub cause: String,
    /// The `ErrorCode` of an error response.
    pub error_code: &'static str,
}

pub fn refuse(spec: FaultSpec, cause: impl ToString) -> Refusal {
    let error_code = match spec.name {
        "invalid_client" | "InvalidClientIdentifier" => "invalid_client",
        "UnSupportedGrantType" => "unsupported_grant_type",
        _ => "invalid_request",
    };
    Refusal {
        spec,
        cause: cause.to_string(),
        error_code,
    }
}

/// A missing request parameter.
pub fn required(parameter: &str) -> Refusal {
    refuse(INVALID_REQUEST, format!("Required param : {parameter}"))
}

/// A refusal carried over from consumer or product checks.
pub fn denied(spec: FaultSpec) -> Refusal {
    refuse(spec, spec.message)
}

/// An unknown client or a wrong secret. Its fault name depends on
/// whether the policy generates the response.
pub fn invalid_client(generate_response: bool, cause: &str) -> Refusal {
    let spec = if generate_response {
        INVALID_CLIENT
    } else {
        INVALID_CLIENT_IDENTIFIER
    };
    refuse(spec, cause)
}

impl Refusal {
    pub fn into_fault(self, ctx: &mut MessageContext, policy: &str, respond: bool) -> Fault {
        let mut fault = self.spec.fail(ctx, FAMILY, policy, &[&self.cause]);
        if fault.message.is_empty() {
            fault.message = self.cause.clone();
        }
        ctx.set(&format!("{FAMILY}.{policy}.fault.name"), self.spec.name);
        ctx.set(
            &format!("{FAMILY}.{policy}.fault.cause"),
            fault.message.as_str(),
        );
        if respond {
            let mut response = Message::response(self.spec.status);
            response.headers.set("Content-Type", "application/json");
            let body = json!({"ErrorCode": self.error_code, "Error": fault.message});
            response.body = body.to_string().into_bytes();
            fault.response = Some(Box::new(response));
        }
        fault
    }
}
