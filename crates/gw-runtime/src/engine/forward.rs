//! What happens between the proxy request flows and the proxy response
//! flows: the target endpoint's flows and the backend call.

use super::exchange::{Flight, Stage, State};
use super::skip::skipping;
use crate::deployment::compiled::{CompiledRoute, Destination};
use gw_core::Fault;

pub async fn forward(
    flight: Flight<'_>,
    state: &mut State,
    route: Option<&CompiledRoute>,
) -> Result<(), Fault> {
    match route.map(|r| &r.destination) {
        None | Some(Destination::Null) => Ok(()),
        Some(Destination::Url(target)) => {
            let http = flight.env.services.http.clone();
            target.send(http.as_ref(), &mut state.ctx).await
        }
        Some(Destination::Endpoint(index)) => target_leg(flight, state, *index).await,
    }
}

async fn target_leg(flight: Flight<'_>, state: &mut State, index: usize) -> Result<(), Fault> {
    let (env, target) = (flight.env, &flight.proxy.target_endpoints[index]);
    state.target = Some(index);
    state.enter(Stage::TargetRequest);
    state.ctx.set("target.name", target.name.as_str());
    state.ctx.set("route.target", target.name.as_str());
    env.run_hook(&env.hooks.pre_target, &mut state.ctx).await?;
    let chosen = target.flows.select(&state.ctx);
    target
        .flows
        .request(flight.runner, chosen, &mut state.ctx)
        .await?;
    if !skipping(&state.ctx) {
        target.connection.send(env, &mut state.ctx).await?;
    }
    state.enter(Stage::TargetResponse);
    state.ctx.in_response = true;
    target
        .flows
        .response(flight.runner, chosen, &mut state.ctx)
        .await?;
    env.run_hook(&env.hooks.post_target, &mut state.ctx).await
}
