//! Mediation policies: they read, build and transform messages.

pub mod assign_message;
pub mod extract_variables;
pub mod raise_fault;

use gw_core::PolicyRegistry;

pub fn register(registry: &mut PolicyRegistry) {
    registry.register("AssignMessage", assign_message::factory);
    registry.register("ExtractVariables", extract_variables::factory);
    registry.register("RaiseFault", raise_fault::factory);
}
