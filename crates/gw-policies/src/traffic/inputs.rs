//! Inputs SpikeArrest and Quota read the same way.

use super::faults::{self, FAMILY};
use gw_core::{Fault, MessageContext};
use gw_kit::{variable_text, RefOrValue};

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
    variable_text(ctx, name).unwrap_or_default()
}

/// The part of a counter key that scopes it to the deployed proxy, from
/// what the runtime recorded about the request, never from variables.
pub fn proxy_scope(ctx: &MessageContext) -> String {
    let info = ctx.info();
    format!("{}|{}|{}", info.organization, info.environment, info.proxy)
}
