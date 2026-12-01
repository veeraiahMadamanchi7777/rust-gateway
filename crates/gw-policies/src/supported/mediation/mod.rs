//! What the mediation policies read from their configuration, one file
//! per policy. Update a policy's file in the same change that makes it
//! read something new.

mod access_entity;
mod assign_message;
mod extract_variables;
mod json_to_xml;
mod key_value_map_operations;
mod raise_fault;
mod xml_to_json;

use super::PolicySupport;

pub const POLICIES: &[PolicySupport] = &[
    access_entity::SUPPORT,
    assign_message::SUPPORT,
    extract_variables::SUPPORT,
    json_to_xml::SUPPORT,
    key_value_map_operations::SUPPORT,
    raise_fault::SUPPORT,
    xml_to_json::SUPPORT,
];
