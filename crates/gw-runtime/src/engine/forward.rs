//! What happens between the proxy request flows and the proxy response
//! flows: the target endpoint's flows and the backend call.

use super::buffering;
use super::exchange::{Flight, Stage, State};
use super::skip::skipping;
use crate::deployment::compiled::{CompiledRoute, Destination};
use crate::target::Call;
use gw_core::Fault;

pub async fn forward(
    flight: Flight<'_>,
    state: &mut State,
    route: Option<&CompiledRoute>,
) -> Result<(), Fault> {
    match route.map(|r| &r.destination) {
        None | Some(Destination::Null) => Ok(()),
        Some(Destination::Url(target)) => {
            buffering::target_request(flight, state, None).await?;
            let (env, ctx, bodies) = (flight.env, &mut state.ctx, &mut state.bodies);
            target.send(Call { env, ctx, bodies }).await
        }
        Some(Destination::Endpoint(index)) => target_leg(flight, state, *index).await,
    }
}

async fn target_leg(flight: Flight<'_>, state: &mut State, index: usize) -> Result<(), Fault> {
    let (env, target) = (flight.env, &flight.proxy.target_endpoints[index]);
    state.target = Some(index);
    state.enter(Stage::TargetRequest);
    buffering::target_request(flight, state, target.connection.properties()).await?;
    state.ctx.set_built_in("target.name", target.name.as_str());
    state.ctx.set("route.target", target.name.as_str());
    env.run_hook(("PreTargetFlowHook", &env.hooks.pre_target), &mut state.ctx)
        .await?;
    let chosen = target.flows.select(&state.ctx);
    target
        .flows
        .request(flight.runner, chosen, &mut state.ctx)
        .await?;
    if !skipping(&state.ctx) {
        let (ctx, bodies) = (&mut state.ctx, &mut state.bodies);
        env.observer.target_started(ctx, &target.name);
        let sent = target.connection.send(env, ctx, bodies).await;
        // An error status is an answer too; a connect or I/O error is not.
        if ctx.in_response {
            env.observer.target_responded(ctx, &target.name);
        }
        sent?;
    }
    state.enter(Stage::TargetResponse);
    state.ctx.in_response = true;
    target
        .flows
        .response(flight.runner, chosen, &mut state.ctx)
        .await?;
    env.run_hook(
        ("PostTargetFlowHook", &env.hooks.post_target),
        &mut state.ctx,
    )
    .await
}
