//! Traffic management policies.

mod faults;
mod spike_arrest;

pub fn register(registry: &mut gw_core::PolicyRegistry) {
    registry.register("SpikeArrest", spike_arrest::factory);
}
