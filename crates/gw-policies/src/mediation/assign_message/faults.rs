use gw_core::{Fault, MessageContext};
use gw_kit::{FaultDef, MutateError};

pub const UNRESOLVED_VARIABLE: FaultDef = FaultDef::new(
    "steps.assignmessage.UnresolvedVariable",
    500,
    "AssignMessage[{policy}]: unresolved variable {0}",
);
pub const VARIABLE_OF_NON_MSG_TYPE: FaultDef = FaultDef::new(
    "steps.assignmessage.VariableOfNonMsgType",
    500,
    "AssignMessage[{policy}]: value of variable {0} is not of type Message",
);

pub fn raise(ctx: &mut MessageContext, policy: &str, error: MutateError) -> Fault {
    match error {
        MutateError::UnresolvedVariable(name) => UNRESOLVED_VARIABLE.raise(ctx, policy, &[&name]),
        MutateError::NotAMessage(name) => VARIABLE_OF_NON_MSG_TYPE.raise(ctx, policy, &[&name]),
    }
}
