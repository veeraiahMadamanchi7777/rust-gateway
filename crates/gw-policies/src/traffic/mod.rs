//! Traffic management policies.

mod cache;
mod faults;
mod inputs;
mod node;
mod quota;
mod reset_quota;
mod spike_arrest;

pub fn register(registry: &mut gw_core::PolicyRegistry) {
    registry.register("InvalidateCache", cache::invalidate::factory);
    registry.register("LookupCache", cache::lookup::factory);
    registry.register("PopulateCache", cache::populate::factory);
    registry.register("ResponseCache", cache::response::factory);
    registry.register("Quota", quota::factory);
    registry.register_deployed("ResetQuota", reset_quota::factory);
    registry.register("SpikeArrest", spike_arrest::factory);
}
