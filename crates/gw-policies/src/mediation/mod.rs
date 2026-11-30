//! Mediation policies: they read, build and transform messages.

pub mod assign_message;

use gw_core::PolicyRegistry;

pub fn register(registry: &mut PolicyRegistry) {
    registry.register("AssignMessage", assign_message::factory);
}
