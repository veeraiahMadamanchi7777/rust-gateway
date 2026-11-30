//! Security policies.

mod access_control;
mod basic_authentication;
mod consumer;
mod consumer_vars;
pub mod cors;
mod faults;
mod hmac;
mod json_threat_protection;
mod jwt;
mod oauth_v2;
mod product_match;
mod regex_protection;
mod verify_api_key;
mod xml_threat_protection;

pub fn register(registry: &mut gw_core::PolicyRegistry) {
    registry.register("AccessControl", access_control::factory);
    registry.register("BasicAuthentication", basic_authentication::factory);
    registry.register("CORS", cors::factory);
    registry.register("DecodeJWT", jwt::decode::factory);
    registry.register("GenerateJWT", jwt::generate::factory);
    registry.register("HMAC", hmac::factory);
    registry.register("JSONThreatProtection", json_threat_protection::factory);
    registry.register("OAuthV2", oauth_v2::factory);
    registry.register("RegularExpressionProtection", regex_protection::factory);
    registry.register("VerifyAPIKey", verify_api_key::factory);
    registry.register("VerifyJWT", jwt::verify::factory);
    registry.register("XMLThreatProtection", xml_threat_protection::factory);
}
