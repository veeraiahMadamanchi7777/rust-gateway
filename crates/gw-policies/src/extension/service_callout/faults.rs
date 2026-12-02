use gw_kit::FaultSpec;

pub const EXECUTION_FAILED: FaultSpec = FaultSpec::from_code(
    "steps.servicecallout.ExecutionFailed",
    500,
    "Execution of ServiceCallout {policy} failed. Reason: {0}",
);
pub const REQUEST_VARIABLE_NOT_MESSAGE_TYPE: FaultSpec = FaultSpec::from_code(
    "steps.servicecallout.RequestVariableNotMessageType",
    500,
    "ServiceCallout[{policy}]: request variable {0} value is not of type Message",
);
pub const REQUEST_VARIABLE_NOT_REQUEST_MESSAGE_TYPE: FaultSpec = FaultSpec::from_code(
    "steps.servicecallout.RequestVariableNotRequestMessageType",
    500,
    "ServiceCallout[{policy}]: request variable {0} value is not of type Request Message",
);
/// Gateway-only: `<AwsSigV4>` found no credential where it was told to
/// look; the reason names the variable, never a value.
pub const AWS_SIGV4_CREDENTIALS_MISSING: FaultSpec = FaultSpec::from_code(
    "steps.servicecallout.AwsSigV4CredentialsMissing",
    500,
    "ServiceCallout[{policy}]: AWS Signature Version 4: {0}",
);
