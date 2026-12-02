use super::Refusal;
use gw_core::ports::StoreError;
use gw_core::{Fault, MessageContext};

/// One entry of a fault catalog: everything Apigee documents about a
/// fault, declared once as a `const` and raised from wherever the policy
/// detects it.
///
/// The message may contain `{policy}` (the policy's name) and positional
/// `{0}`, `{1}`... holes, filled when the fault is raised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultSpec {
    /// The code prefix, such as `policies.ratelimit`.
    pub prefix: &'static str,
    /// The fault name matched by `fault.name`, such as `QuotaViolation`.
    pub name: &'static str,
    pub status: u16,
    pub message: &'static str,
    /// The prefix of the `<family>.<policy>.failed` variable when it is
    /// not the family in the code; `""` takes it from the code.
    pub failed: &'static str,
}

impl FaultSpec {
    pub const fn new(
        prefix: &'static str,
        name: &'static str,
        status: u16,
        message: &'static str,
    ) -> Self {
        FaultSpec {
            prefix,
            name,
            status,
            message,
            failed: "",
        }
    }

    /// The same fault, setting `<family>.<policy>.failed` when raised.
    pub const fn failed_as(mut self, family: &'static str) -> Self {
        self.failed = family;
        self
    }

    /// The fault with the values for its message, raised later by whoever
    /// knows the policy and holds the context.
    pub fn with(&self, args: &[&str]) -> Refusal {
        Refusal::new(*self, args)
    }

    /// Declare a fault by its full code, such as
    /// `steps.assignmessage.UnresolvedVariable`: the name is the part after
    /// the last dot.
    pub const fn from_code(code: &'static str, status: u16, message: &'static str) -> Self {
        let bytes = code.as_bytes();
        let mut i = bytes.len();
        while i > 0 && bytes[i - 1] != b'.' {
            i -= 1;
        }
        let (prefix, name) = match i {
            0 => ("", code),
            _ => {
                let (head, name) = code.split_at(i);
                (head.split_at(i - 1).0, name)
            }
        };
        FaultSpec::new(prefix, name, status, message)
    }

    /// The full error code, such as `policies.ratelimit.QuotaViolation`.
    pub fn code(&self) -> String {
        match self.prefix {
            "" => self.name.to_string(),
            prefix => format!("{prefix}.{}", self.name),
        }
    }

    /// The policy family in the code (`assignmessage` in
    /// `steps.assignmessage.X`), which prefixes `<family>.<policy>.failed`.
    pub fn family(&self) -> &'static str {
        match self.failed {
            "" => self.prefix.rsplit('.').next().unwrap_or(""),
            family => family,
        }
    }

    /// Build the fault for a policy, filling the message placeholders.
    pub fn fault(&self, policy: &str, args: &[&str]) -> Fault {
        let mut message = self.message.replace("{policy}", policy);
        for (i, arg) in args.iter().enumerate() {
            message = message.replace(&format!("{{{i}}}"), arg);
        }
        Fault::new(self.name, &self.code(), self.status, &message).from_policy(policy)
    }

    /// As [`fault`](Self::fault), and also set `<family>.<policy>.failed`
    /// with the catalog's family, as Apigee does when a policy fails.
    pub fn raise(&self, ctx: &mut MessageContext, policy: &str, args: &[&str]) -> Fault {
        self.fail(ctx, self.family(), policy, args)
    }

    /// As [`raise`](Self::raise) with the family given here. Prefer
    /// declaring the family in the catalog (`failed = "..."`).
    pub fn fail(
        &self,
        ctx: &mut MessageContext,
        family: &str,
        policy: &str,
        args: &[&str],
    ) -> Fault {
        ctx.set(&format!("{family}.{policy}.failed"), true);
        self.fault(policy, args)
    }
}

/// The fault of a policy that could not reach a store it depends on.
pub fn store_fault(policy: &str, error: StoreError) -> Fault {
    let message = error.to_string();
    Fault::new(
        "StoreUnavailable",
        "internal.StoreUnavailable",
        500,
        &message,
    )
    .from_policy(policy)
}

/// Declare the faults of one policy family in one place. The optional
/// `failed = "..."` names the `<family>.<policy>.failed` variable's family
/// when it differs from the code's:
///
/// ```
/// gw_kit::fault_catalog! { "policies.ratelimit" =>
///     SPIKE_ARREST_VIOLATION: SpikeArrestViolation, 429, "Spike arrest violation. Allowed rate : {0}";
/// }
/// assert_eq!(SPIKE_ARREST_VIOLATION.code(), "policies.ratelimit.SpikeArrestViolation");
/// gw_kit::fault_catalog! { "steps.jsonthreatprotection", failed = "jsonattack" =>
///     EXECUTION_FAILED: ExecutionFailed, 500, "{0}";
/// }
/// assert_eq!(EXECUTION_FAILED.family(), "jsonattack");
/// ```
#[macro_export]
macro_rules! fault_catalog {
    ($prefix:literal => $($konst:ident : $name:ident, $status:literal, $message:literal;)+) => {
        $crate::fault_catalog! { $prefix, failed = "" => $($konst : $name, $status, $message;)+ }
    };
    ($prefix:literal, failed = $failed:literal => $($konst:ident : $name:ident, $status:literal, $message:literal;)+) => {
        $(pub const $konst: $crate::FaultSpec =
            $crate::FaultSpec::new($prefix, stringify!($name), $status, $message)
                .failed_as($failed);)+
    };
}
