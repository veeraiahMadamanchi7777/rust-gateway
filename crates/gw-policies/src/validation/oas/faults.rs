//! The runtime errors of Apigee's OASValidation page, and the fault
//! variables it documents: `fault.category` (`Step`), `fault.subcategory`
//! (`OASValidationFailure`), `fault.reason` and
//! `OASValidation.{policy_name}.failed`.

use gw_core::{Fault, MessageContext};
use gw_kit::FaultSpec;

gw_kit::fault_catalog! { "steps.oasvalidation", failed = "OASValidation" =>
    REQUEST_FAILED: Failed, 400, "OASValidation {policy} with resource \"{0}\": failed with reason: \"[ERROR - {1}: []]\"";
    RESPONSE_FAILED: Failed, 500, "OASValidation {policy} with resource \"{0}\": failed with reason: \"[ERROR - {1}: []]\"";
    SOURCE_UNAVAILABLE: SourceMessageNotAvailable, 500, "OASValidation {policy}: the source message {0} is not available";
    NON_MESSAGE_VARIABLE: NonMessageVariable, 500, "OASValidation {policy}: the variable {0} is not a message";
}

/// Why the policy rejects the message.
pub enum Failure {
    /// The message does not conform: the reason, and whether it is a
    /// response (500) rather than a request (400).
    Invalid { reason: String, response: bool },
    /// `<Source>` names nothing.
    SourceUnavailable,
    /// `<Source>` names a variable that is not a message.
    NotAMessage,
}

/// Raise the fault for a failure, setting the documented variables.
pub fn raise(
    ctx: &mut MessageContext,
    policy: &str,
    url: &str,
    source: &str,
    failure: Failure,
) -> Fault {
    let fault = match &failure {
        Failure::Invalid { reason, response } => {
            let spec: FaultSpec = if *response {
                RESPONSE_FAILED
            } else {
                REQUEST_FAILED
            };
            spec.raise(ctx, policy, &[url, reason])
        }
        Failure::SourceUnavailable => SOURCE_UNAVAILABLE.raise(ctx, policy, &[source]),
        Failure::NotAMessage => NON_MESSAGE_VARIABLE.raise(ctx, policy, &[source]),
    };
    ctx.set("fault.category", "Step");
    ctx.set("fault.subcategory", "OASValidationFailure");
    ctx.set("fault.reason", fault.message.as_str());
    fault
}
