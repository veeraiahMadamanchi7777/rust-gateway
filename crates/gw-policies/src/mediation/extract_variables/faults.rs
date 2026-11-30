use gw_kit::FaultDef;

pub const EXECUTION_FAILED: FaultDef = FaultDef::new(
    "steps.extractvariables.ExecutionFailed",
    500,
    "Failed to execute the ExtractVariables: {policy}: {0}",
);
pub const SOURCE_MESSAGE_NOT_AVAILABLE: FaultDef = FaultDef::new(
    "steps.extractvariables.SourceMessageNotAvailable",
    500,
    "{0} message is not available for ExtractVariable: {policy}",
);
pub const JSON_PATH_PARSING_FAILURE: FaultDef = FaultDef::new(
    "steps.extractvariables.JsonPathParsingFailure",
    500,
    "ExtractVariables {policy}: Json path parsing failed for flow variables {0}",
);
pub const UNABLE_TO_CAST: FaultDef = FaultDef::new(
    "steps.extractvariables.UnableToCast",
    500,
    "ExtractVariables {policy}: unable to cast value {0} to {1}",
);
