//! Policies that validate a message against a contract: OASValidation.

mod oas;

pub fn register(registry: &mut gw_core::PolicyRegistry) {
    registry.register("OASValidation", oas::factory);
}
