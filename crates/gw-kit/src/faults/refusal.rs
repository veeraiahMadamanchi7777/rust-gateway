//! A fault and the values for its message, not yet tied to a policy:
//! what the parts of a policy return, so that they need neither the
//! policy's name nor the context.

use super::FaultSpec;
use gw_core::{Fault, MessageContext};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub spec: FaultSpec,
    pub args: Vec<String>,
}

impl Refusal {
    pub fn new(spec: FaultSpec, args: &[&str]) -> Self {
        Refusal {
            spec,
            args: args.iter().map(|arg| arg.to_string()).collect(),
        }
    }

    fn args(&self) -> Vec<&str> {
        self.args.iter().map(String::as_str).collect()
    }

    /// The fault for `policy`, without setting `.failed`.
    pub fn fault(&self, policy: &str) -> Fault {
        self.spec.fault(policy, &self.args())
    }

    /// The fault for `policy`, setting `<family>.<policy>.failed`.
    pub fn raise(&self, ctx: &mut MessageContext, policy: &str) -> Fault {
        self.spec.raise(ctx, policy, &self.args())
    }
}
