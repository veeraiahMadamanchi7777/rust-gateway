//! Mediation policies, built from their XML and run at the policy boundary.
//! Expected values come from the Apigee policy reference pages.

mod medext_support;

#[path = "mediation/access_entity.rs"]
mod access_entity;
#[path = "mediation/assign_message.rs"]
mod assign_message;
#[path = "mediation/assign_message_targets.rs"]
mod assign_message_targets;
#[path = "mediation/extract_variables.rs"]
mod extract_variables;
#[path = "mediation/json_to_xml.rs"]
mod json_to_xml;
#[path = "mediation/key_value_map_operations.rs"]
mod key_value_map_operations;
#[path = "mediation/raise_fault.rs"]
mod raise_fault;
#[path = "mediation/xml_to_json.rs"]
mod xml_to_json;
