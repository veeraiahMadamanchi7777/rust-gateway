//! What MuleSoft documents for a refusal, where the Apigee policy answers
//! otherwise: a step of the API's DefaultFaultRule, run only when that
//! policy failed, sets the status or a header and keeps the fault's body.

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

/// Set the header `name` on the fault's answer when `condition` holds,
/// such as `WWW-Authenticate` on a refused client id.
pub fn header(out: &mut Out, condition: String, name: &str, value: &str) {
    out.policy_if(Stage::Fault, "AssignMessage", condition, |p| {
        p.path("Set/Headers/Header").attr("name", name).text(value);
        p.child("IgnoreUnresolvedVariables").text("true");
        let to = p.child("AssignTo");
        to.attr("createNew", "false").attr("transport", "http");
        to.attr("type", "response");
    });
}
