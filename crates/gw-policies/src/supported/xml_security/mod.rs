//! What the content-protection policies read, one file per policy.

mod regular_expression_protection;
mod xml_threat_protection;

use super::PolicySupport;

pub const POLICIES: &[PolicySupport] = &[
    regular_expression_protection::SUPPORT,
    xml_threat_protection::SUPPORT,
];
