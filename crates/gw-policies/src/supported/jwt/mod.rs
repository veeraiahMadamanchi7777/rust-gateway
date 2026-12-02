//! What the JWT policies read from their configuration, one file per
//! policy. Update the entry in the same change that makes a policy read
//! something new.

mod generate;
mod verify;

use super::PolicySupport;

pub const POLICIES: &[PolicySupport] = &[
    PolicySupport {
        kind: "DecodeJWT",
        reads: &["Source"],
    },
    generate::SUPPORT,
    verify::SUPPORT,
];
