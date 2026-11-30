//! What the content-protection policies read, one file per policy.

mod regular_expression_protection;

use super::PolicySupport;

pub const POLICIES: &[PolicySupport] = &[regular_expression_protection::SUPPORT];
