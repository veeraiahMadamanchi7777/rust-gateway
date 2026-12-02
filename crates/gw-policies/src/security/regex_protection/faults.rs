//! The faults of RegularExpressionProtection.
//!
//! The reference page (`#runtime-errors`) gives each fault's name and
//! message, and `#fault-variables` the `regularexpressionprotection`
//! prefix of the `.failed` variable. It gives neither the code prefix nor
//! the HTTP status: `steps.regexprotection`, 400 for a detected threat
//! and 500 for the rest are what Apigee is known to return, and the
//! scenarios that pin them are tagged `@assumed`. `InstantiationFailed`
//! is not here: a policy that cannot be built is refused at deployment.

gw_kit::fault_catalog! { "steps.regexprotection", failed = "regularexpressionprotection" =>
    THREAT_DETECTED: ThreatDetected, 400, "Regular Expression Threat Detected in {0}: regex: {1} input: {2}";
    EXECUTION_FAILED: ExecutionFailed, 500, "Failed to execute the RegularExpressionProtection StepDefinition {0}. Reason: {1}";
    NON_MESSAGE_VARIABLE: NonMessageVariable, 500, "Variable {0} does not resolve to a Message";
    SOURCE_NOT_AVAILABLE: SourceMessageNotAvailable, 500, "{0} message is not available for RegularExpressionProtection StepDefinition {1}";
    VARIABLE_RESOLUTION_FAILED: VariableResolutionFailed, 500, "Failed to resolve variable {0}";
}

/// A fault to raise, with the values for its message.
pub type Failure = gw_kit::Refusal;
