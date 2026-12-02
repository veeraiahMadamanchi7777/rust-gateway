//! What the validation policies read from their configuration. Update the
//! entry in the same change that makes a policy read something new.

use super::PolicySupport;

pub const POLICIES: &[PolicySupport] = &[PolicySupport {
    kind: "OASValidation",
    reads: &[
        "OASResource",
        "Source",
        "Options",
        "Options/ValidateMessageBody",
        "Options/AllowUnspecifiedParameters",
        "Options/AllowUnspecifiedParameters/Header",
        "Options/AllowUnspecifiedParameters/Query",
        "Options/AllowUnspecifiedParameters/Cookie",
    ],
}];
