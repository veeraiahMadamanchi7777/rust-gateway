//! Traffic management policies.

mod faults;
mod inputs;
mod quota;
mod reset_quota;
mod spike_arrest;

pub fn register(registry: &mut gw_core::PolicyRegistry) {
    registry.register("Quota", quota::factory);
    registry.register("ResetQuota", reset_quota::factory);
    registry.register("SpikeArrest", spike_arrest::factory);
}
