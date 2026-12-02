//! The status MuleSoft documents for a refusal, where the Apigee policy
//! answers another: a step of the API's DefaultFaultRule, run only when
//! that policy failed, sets the status and keeps the fault's body.

use crate::prelude::*;

/// Answer `status` (`reason` as the reason phrase) when `condition`
/// holds in the DefaultFaultRule, such as `jsonattack.<policy>.failed = true`.
pub fn status(out: &mut Out, condition: String, status: u16, reason: &str) {
    out.policy_if(Stage::Fault, "AssignMessage", condition, |p| {
        p.path("Set/StatusCode").text(status.to_string());
        p.path("Set/ReasonPhrase").text(reason);
        p.child("IgnoreUnresolvedVariables").text("true");
        let to = p.child("AssignTo");
        to.attr("createNew", "false").attr("transport", "http");
        to.attr("type", "response");
    });
}
