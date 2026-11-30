use crate::deployment::compiled::{CompiledProxyEndpoint, CompiledRoute, Destination};
use gw_core::MessageContext;

/// The first route rule whose condition holds; one without a condition
/// always does. No match means no backend call, like a null route.
pub fn select<'a>(
    endpoint: &'a CompiledProxyEndpoint,
    ctx: &mut MessageContext,
) -> Option<&'a CompiledRoute> {
    let holds = |rule: &&CompiledRoute| rule.condition.as_ref().is_none_or(|c| c.evaluate(ctx));
    let route = endpoint.routes.iter().find(holds)?;
    ctx.set("route.name", route.name.as_str());
    match &route.destination {
        Destination::Url(target) => ctx.set("route.target", target.label()),
        Destination::Endpoint(_) | Destination::Null => {}
    }
    Some(route)
}
