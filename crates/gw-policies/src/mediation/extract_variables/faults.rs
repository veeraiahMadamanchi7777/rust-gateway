use gw_core::{Fault, MessageContext};
use gw_kit::FaultSpec;

pub const EXECUTION_FAILED: FaultSpec = FaultSpec::from_code(
    "steps.extractvariables.ExecutionFailed",
    500,
    "Failed to execute the ExtractVariables: {policy}: {0}",
);
pub const IMMUTABLE_VARIABLE: FaultSpec = FaultSpec::from_code(
    "steps.extractvariables.ImmutableVariable",
    500,
    "ExtractVariables {policy}: the variable {0} is immutable",
);
pub const INVALID_JSON_PATH: FaultSpec = FaultSpec::from_code(
    "steps.extractvariables.InvalidJSONPath",
    500,
    "Invalid JSON path {0} in policy {policy}.",
);
pub const JSON_PATH_PARSING_FAILURE: FaultSpec = FaultSpec::from_code(
    "steps.extractvariables.JsonPathParsingFailure",
    500,
    "ExtractVariables {policy}: Json path parsing failed for flow variables {0}",
);
pub const SET_VARIABLE_FAILED: FaultSpec = FaultSpec::from_code(
    "steps.extractvariables.SetVariableFailed",
    500,
    "Failed to set variable {0} value {1} from ExtractVariables: {policy}",
);
pub const SOURCE_MESSAGE_NOT_AVAILABLE: FaultSpec = FaultSpec::from_code(
    "steps.extractvariables.SourceMessageNotAvailable",
    500,
    "{0} message is not available for ExtractVariable: {policy}",
);
pub const UNABLE_TO_CAST: FaultSpec = FaultSpec::from_code(
    "steps.extractvariables.UnableToCast",
    500,
    "ExtractVariables {policy}: unable to cast value {0} to {1}",
);

/// A fault waiting for the policy name: what the parts of the policy
/// return, so that they need no access to the context.
#[derive(Debug)]
pub struct Failure {
    fault: FaultSpec,
    args: Vec<String>,
}

impl Failure {
    pub fn new(fault: FaultSpec, args: &[&str]) -> Self {
        Failure {
            fault,
            args: args.iter().map(|arg| arg.to_string()).collect(),
        }
    }

    /// Build the fault and set `extractvariables.<policy>.failed`.
    pub fn raise(&self, ctx: &mut MessageContext, policy: &str) -> Fault {
        let args: Vec<&str> = self.args.iter().map(String::as_str).collect();
        self.fault.raise(ctx, policy, &args)
    }
}
