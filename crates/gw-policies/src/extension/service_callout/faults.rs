use gw_kit::FaultDef;

pub const EXECUTION_FAILED: FaultDef = FaultDef::new(
    "steps.servicecallout.ExecutionFailed",
    500,
    "Execution of ServiceCallout {policy} failed. Reason: {0}",
);
pub const REQUEST_VARIABLE_NOT_MESSAGE_TYPE: FaultDef = FaultDef::new(
    "steps.servicecallout.RequestVariableNotMessageType",
    500,
    "ServiceCallout[{policy}]: request variable {0} value is not of type Message",
);
pub const REQUEST_VARIABLE_NOT_REQUEST_MESSAGE_TYPE: FaultDef = FaultDef::new(
    "steps.servicecallout.RequestVariableNotRequestMessageType",
    500,
    "ServiceCallout[{policy}]: request variable {0} value is not of type Request Message",
);
