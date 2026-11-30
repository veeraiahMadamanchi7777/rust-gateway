//! Security policies.

mod access_control;
mod basic_authentication;
mod consumer;
mod consumer_vars;
pub mod cors;
pub mod entities;
mod faults;
mod product_match;
mod verify_api_key;

pub fn register(registry: &mut gw_core::PolicyRegistry) {
    registry.register("AccessControl", access_control::factory);
    registry.register("BasicAuthentication", basic_authentication::factory);
    registry.register("CORS", cors::factory);
    registry.register("VerifyAPIKey", verify_api_key::factory);
}
