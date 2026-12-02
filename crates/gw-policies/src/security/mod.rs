//! Security policies.

/// Unwrap the `Ok` of a refusal result, or return the refusal.
macro_rules! attempt {
    ($outcome:expr) => {
        match $outcome {
            Ok(value) => value,
            Err(refusal) => return Ok(Err(refusal)),
        }
    };
}

mod access_control;
mod basic_authentication;
mod cache_expiry;
mod consumer;
mod consumer_vars;
pub(crate) use consumer_vars::PRODUCT_WIDE;
pub mod cors;
mod faults;
mod hmac;
mod json_threat_protection;
mod jwt;
mod oauth_info;
mod oauth_v2;
mod product_match;
mod regex_protection;
mod verify_api_key;
mod xml_threat_protection;

pub fn register(registry: &mut gw_core::PolicyRegistry) {
    registry.register("AccessControl", access_control::factory);
    registry.register("BasicAuthentication", basic_authentication::factory);
    registry.register("CORS", cors::factory);
    registry.on_response(cors::apply_response_headers);
    registry.register("DecodeJWT", jwt::decode::factory);
    registry.register("GenerateJWT", jwt::generate::factory);
    registry.register("HMAC", hmac::factory);
    registry.register("JSONThreatProtection", json_threat_protection::factory);
    registry.register("OAuthV2", oauth_v2::factory);
    registry.register("GetOAuthV2Info", oauth_info::get::factory);
    registry.register("SetOAuthV2Info", oauth_info::set::factory);
    registry.register("DeleteOAuthV2Info", oauth_info::delete::factory);
    registry.register("RevokeOAuthV2", oauth_info::revoke::factory);
    registry.register("RegularExpressionProtection", regex_protection::factory);
    registry.register("VerifyAPIKey", verify_api_key::factory);
    registry.register("VerifyJWT", jwt::verify::factory);
    registry.register("XMLThreatProtection", xml_threat_protection::factory);
}
