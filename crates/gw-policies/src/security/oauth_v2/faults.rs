//! Fault catalog of the OAuthV2 policy, and why a request is refused.
//! How a refusal reaches the client is in `error_response`.

use gw_kit::FaultSpec;

gw_kit::fault_catalog! { "steps.oauth.v2", failed = "oauthV2" =>
    ACCESS_TOKEN_EXPIRED: access_token_expired, 401, "Access Token expired";
    ACCESS_TOKEN_NOT_APPROVED: access_token_not_approved, 401, "Access Token not approved";
    APIPRODUCT_DOESNOT_EXIST: apiproduct_doesnot_exist, 401, "The API product does not exist for the access token";
    FAILED_TO_RESOLVE_ACCESS_TOKEN: FailedToResolveAccessToken, 500, "Failed to resolve access token variable {0}";
    FAILED_TO_RESOLVE_AUTHORIZATION_CODE: FailedToResolveAuthorizationCode, 500, "Failed to resolve authorization code variable {0}";
    FAILED_TO_RESOLVE_CLIENT_ID: FailedToResolveClientId, 500, "Failed to resolve client id variable {0}";
    FAILED_TO_RESOLVE_REFRESH_TOKEN: FailedToResolveRefreshToken, 500, "Failed to resolve refresh token variable {0}";
    FAILED_TO_RESOLVE_TOKEN: FailedToResolveToken, 500, "Failed to resolve token variable {0}";
    INSUFFICIENT_SCOPE: InsufficientScope, 403, "Required scope(s) : {0}";
    INVALID_CLIENT: invalid_client, 401, "{0}";
    INVALID_CLIENT_IDENTIFIER: InvalidClientIdentifier, 500, "{0}";
    INVALID_REQUEST: InvalidRequest, 400, "{0}";
    INVALID_REQUEST_CLIENT: InvalidRequest, 401, "{0}";
    INVALID_ACCESS_TOKEN: InvalidAccessToken, 401, "Invalid access token";
    INVALID_TOKEN_TYPE: InvalidTokenType, 500, "Invalid token type : {0}";
    NO_PRODUCT_MATCH: InvalidAPICallAsNoApiProductMatchFound, 401, "Invalid API call as no apiproduct match found";
    UNSUPPORTED_GRANT_TYPE: UnSupportedGrantType, 500, "Unsupported grant type : {0}";
}

gw_kit::fault_catalog! { "keymanagement.service", failed = "oauthV2" =>
    UNKNOWN_ACCESS_TOKEN: invalid_access_token, 401, "Invalid Access Token";
    UNKNOWN_REFRESH_TOKEN: invalid_refresh_token, 401, "Invalid Refresh Token";
}

// The JWT access token errors of the verification flow.
gw_kit::fault_catalog! { "oauth.v2", failed = "oauthV2" =>
    JWT_SIGNING_FAILED: JWTSigningFailed, 401, "JWT signing failed: {0}";
    INVALID_JWT_ALGORITHM: InvalidValueForJWTAlgorithm, 401, "Invalid value for the JWT algorithm: {0}";
    INSUFFICIENT_KEY_LENGTH: InsufficientKeyLength, 401, "The key is too short for {0}";
    JWT_ALGORITHM_MISMATCH: JWTAlgorithmMismatch, 401, "The JWT algorithm {0} is not the one the policy expects";
    JWT_DECODING_FAILED: JWTDecodingFailed, 401, "The JWT could not be decoded: {0}";
    MISSING_JWT_CLAIMS: MissingMandatoryClaimsInJWT, 401, "The JWT lacks the mandatory claim {0}";
    INVALID_JWT_SIGNATURE: InvalidJWTSignature, 401, "The JWT signature is invalid";
    INVALID_JWT_TYPE: InvalidTypeInJWTHeader, 401, "The JWT type is not at+JWT";
}

/// Why a request was refused, before it is tied to a policy.
pub struct Refusal {
    pub spec: FaultSpec,
    /// Fills the fault message and is the `Error` of an error response.
    pub cause: String,
    /// The `ErrorCode` of an error response.
    pub error_code: &'static str,
    /// `error` and `error_description` of an RFC 6749 error response,
    /// when they are not derived from the two above.
    pub rfc: Option<&'static (&'static str, &'static str)>,
}

pub fn refuse(spec: FaultSpec, cause: impl ToString) -> Refusal {
    let error_code = match spec.name {
        "invalid_client" | "InvalidClientIdentifier" => "invalid_client",
        _ => "invalid_request",
    };
    Refusal {
        spec,
        cause: cause.to_string(),
        error_code,
        rfc: None,
    }
}

/// A missing token endpoint parameter.
pub fn required(parameter: &str) -> Refusal {
    invalid(format!("Required param : {parameter}"))
}

/// A missing authorization endpoint parameter.
pub fn missing(parameter: &str) -> Refusal {
    invalid(format!(
        "The request is missing a required parameter : {parameter}"
    ))
}

/// A wrong parameter: the `InvalidRequest` fault, status 400.
pub fn invalid(cause: impl ToString) -> Refusal {
    refuse(INVALID_REQUEST, cause)
}

/// A refusal carried over from consumer, product or token checks.
pub fn denied(spec: FaultSpec) -> Refusal {
    refuse(spec, spec.message)
}

/// An unknown client or a wrong secret. Its fault name depends on
/// whether the policy generates the response.
pub fn invalid_client(generate_response: bool, cause: &str) -> Refusal {
    let spec = match generate_response {
        true => INVALID_CLIENT,
        false => INVALID_CLIENT_IDENTIFIER,
    };
    refuse(spec, cause)
}

/// A grant type the policy does not list. With a generated response it
/// is an `invalid_request` with status 400; otherwise the
/// `UnSupportedGrantType` fault.
pub fn unsupported_grant(generate_response: bool, grant_type: &str) -> Refusal {
    match generate_response {
        true => invalid(format!("Unsupported grant type : {grant_type}")),
        false => refuse(UNSUPPORTED_GRANT_TYPE, grant_type),
    }
}

/// A refresh token that is unknown, revoked or of another client.
pub fn invalid_refresh_token() -> Refusal {
    let mut refusal = invalid("Invalid Refresh Token");
    refusal.rfc = Some(&("invalid_grant", "invalid refresh token"));
    refusal
}

/// An expired refresh token, with the two documented error bodies.
pub fn refresh_token_expired() -> Refusal {
    let mut refusal = invalid("Refresh Token expired");
    refusal.error_code = "InvalidRequest";
    refusal.rfc = Some(&("invalid_grant", "refresh token expired"));
    refusal
}
