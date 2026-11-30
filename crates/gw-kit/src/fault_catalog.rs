use gw_core::{Fault, MessageContext};

/// One entry of a policy's fault catalog: everything Apigee documents about
/// a fault, declared once as a `const` next to the policy that raises it.
///
/// The message may contain `{policy}` and positional `{0}`, `{1}` holes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultDef {
    /// The full error code, such as `steps.assignmessage.UnresolvedVariable`.
    pub code: &'static str,
    pub status: u16,
    pub message: &'static str,
}

impl FaultDef {
    pub const fn new(code: &'static str, status: u16, message: &'static str) -> Self {
        FaultDef {
            code,
            status,
            message,
        }
    }

    /// The fault name: the last part of the code, matched by `fault.name`.
    pub fn name(&self) -> &'static str {
        self.code.rsplit('.').next().unwrap_or(self.code)
    }

    /// The policy family in the code (`assignmessage`), which prefixes the
    /// `<family>.<policy>.failed` variable.
    pub fn family(&self) -> &'static str {
        let mut parts = self.code.rsplit('.');
        parts.next();
        parts.next().unwrap_or("")
    }

    pub fn fault(&self, policy: &str, args: &[&str]) -> Fault {
        let mut message = self.message.replace("{policy}", policy);
        for (i, arg) in args.iter().enumerate() {
            message = message.replace(&format!("{{{i}}}"), arg);
        }
        Fault::new(self.name(), self.code, self.status, &message).from_policy(policy)
    }

    /// Build the fault and record `<family>.<policy>.failed = true`, as
    /// Apigee does when a policy fails.
    pub fn raise(&self, ctx: &mut MessageContext, policy: &str, args: &[&str]) -> Fault {
        ctx.set(&format!("{}.{policy}.failed", self.family()), true);
        self.fault(policy, args)
    }
}
