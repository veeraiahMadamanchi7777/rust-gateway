use gw_core::ports::StoreError;
use gw_core::{Fault, MessageContext};

/// One entry of a fault catalog: everything Apigee documents about a
/// fault, declared once and raised from wherever the policy detects it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultSpec {
    /// The code prefix, such as `policies.ratelimit`.
    pub prefix: &'static str,
    /// The fault name matched by `fault.name`, such as `QuotaViolation`.
    pub name: &'static str,
    pub status: u16,
    /// The fault string; `{0}`, `{1}`... are replaced when it is raised.
    pub message: &'static str,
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
        }
    }

    /// The full error code, such as `policies.ratelimit.QuotaViolation`.
    pub fn code(&self) -> String {
        format!("{}.{}", self.prefix, self.name)
    }

    /// Build the fault for a policy, filling the message placeholders.
    pub fn raise(&self, policy: &str, args: &[&str]) -> Fault {
        let mut message = self.message.to_string();
        for (i, arg) in args.iter().enumerate() {
            message = message.replace(&format!("{{{i}}}"), arg);
        }
        Fault::new(self.name, &self.code(), self.status, &message).from_policy(policy)
    }

    /// As [`raise`](Self::raise), and also set `<family>.<policy>.failed`,
    /// the variable Apigee sets when a policy of that family fails.
    pub fn fail(
        &self,
        ctx: &mut MessageContext,
        family: &str,
        policy: &str,
        args: &[&str],
    ) -> Fault {
        ctx.set(&format!("{family}.{policy}.failed"), true);
        self.raise(policy, args)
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

/// Declare the faults of one policy family in one place:
///
/// ```
/// gw_kit::fault_catalog! { "policies.ratelimit" =>
///     SPIKE_ARREST_VIOLATION: SpikeArrestViolation, 429, "Spike arrest violation. Allowed rate : {0}";
/// }
/// assert_eq!(SPIKE_ARREST_VIOLATION.code(), "policies.ratelimit.SpikeArrestViolation");
/// ```
#[macro_export]
macro_rules! fault_catalog {
    ($prefix:literal => $($konst:ident : $name:ident, $status:literal, $message:literal;)+) => {
        $(pub const $konst: $crate::FaultSpec =
            $crate::FaultSpec::new($prefix, stringify!($name), $status, $message);)+
    };
}
