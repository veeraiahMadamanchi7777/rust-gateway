//! Mediation policies, built from their XML and run at the policy boundary.
//! Expected values come from the Apigee policy reference pages.

mod medext_support;

#[path = "mediation/assign_message.rs"]
mod assign_message;
#[path = "mediation/assign_message_targets.rs"]
mod assign_message_targets;
#[path = "mediation/extract_variables.rs"]
mod extract_variables;
#[path = "mediation/raise_fault.rs"]
mod raise_fault;
