//! Mediation policies: they read, build and transform messages.

pub mod assign_message;
pub mod extract_variables;
pub mod json_to_xml;
pub mod raise_fault;
pub mod xml_to_json;

use gw_core::PolicyRegistry;

pub fn register(registry: &mut PolicyRegistry) {
    registry.register("AssignMessage", assign_message::factory);
    registry.register("ExtractVariables", extract_variables::factory);
    registry.register("JSONToXML", json_to_xml::factory);
    registry.register("RaiseFault", raise_fault::factory);
    registry.register("XMLToJSON", xml_to_json::factory);
}
