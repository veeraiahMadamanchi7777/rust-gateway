use gw_core::{Fault, MessageContext};
use gw_kit::{FaultDef, MutateError};

pub const SET_VARIABLE_FAILED: FaultDef = FaultDef::new(
    "steps.assignmessage.SetVariableFailed",
    500,
    "AssignMessage[{policy}]: unable to set variable {0}",
);
pub const UNRESOLVED_VARIABLE: FaultDef = FaultDef::new(
    "steps.assignmessage.UnresolvedVariable",
    500,
    "AssignMessage[{policy}]: unresolved variable {0}",
);
/// The page's example error response names no variable.
pub const VARIABLE_OF_NON_MSG_TYPE: FaultDef = FaultDef::new(
    "steps.assignmessage.VariableOfNonMsgType",
    500,
    "AssignMessage[{policy}]: value of variable is not of type Message",
);

/// The fault for an error, with `assignmessage.<policy>.failed` and, as
/// the page's example fault rule tests it, `assignmessage.failed`.
pub fn raise(ctx: &mut MessageContext, policy: &str, error: MutateError) -> Fault {
    ctx.set("assignmessage.failed", true);
    match error {
        MutateError::UnresolvedVariable(name) => UNRESOLVED_VARIABLE.raise(ctx, policy, &[&name]),
        MutateError::NotAMessage(name) => VARIABLE_OF_NON_MSG_TYPE.raise(ctx, policy, &[&name]),
        MutateError::SetVariableFailed(name) => SET_VARIABLE_FAILED.raise(ctx, policy, &[&name]),
    }
}
