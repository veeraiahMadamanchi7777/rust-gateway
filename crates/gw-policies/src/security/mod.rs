//! Security policies.

mod consumer;
mod consumer_vars;
pub mod entities;
mod faults;
mod product_match;
mod verify_api_key;

pub fn register(registry: &mut gw_core::PolicyRegistry) {
    registry.register("VerifyAPIKey", verify_api_key::factory);
}
