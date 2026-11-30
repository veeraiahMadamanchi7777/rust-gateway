//! Inputs SpikeArrest and Quota read the same way.

use super::faults::{self, FAMILY};
use gw_core::{Fault, MessageContext, Variables};
use gw_kit::RefOrValue;

/// The `<MessageWeight>` of a request: 1 when not configured or not set,
/// a fault when the variable holds something that is not a whole number.
pub fn message_weight(
    ctx: &mut MessageContext,
    weight: &Option<RefOrValue<u64>>,
    policy: &str,
) -> Result<u64, Fault> {
    match weight.as_ref().map(|w| w.resolve_strict(ctx)) {
        None | Some(Ok(None)) => Ok(1),
        Some(Ok(Some(weight))) => Ok(weight),
        Some(Err(text)) => Err(faults::INVALID_MESSAGE_WEIGHT.fail(ctx, FAMILY, policy, &[&text])),
    }
}

/// A flow variable as text; empty when it is not set.
pub fn variable(ctx: &MessageContext, name: &str) -> String {
    ctx.get(name).map(|v| v.to_string()).unwrap_or_default()
}

/// The part of a counter key that scopes it to the deployed proxy.
pub fn proxy_scope(ctx: &MessageContext) -> String {
    let var = |name| variable(ctx, name);
    let (org, env) = (var("organization.name"), var("environment.name"));
    format!("{org}|{env}|{}", var("apiproxy.name"))
}
