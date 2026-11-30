//! One request from the first flow hook to the response for the client.

use super::skip::skipping;
use super::step_runner::StepRunner;
use super::{buffering, fault, forward, route, variables, AfterSend, ClientInfo, Handled};
use crate::deployment::compiled::{CompiledProxy, CompiledProxyEndpoint};
use crate::deployment::Environment;
use crate::router::Matched;
use crate::target::{faults, Bodies};
use gw_core::ports::BodyStream;
use gw_core::{Fault, Message, MessageContext};
use std::sync::Arc;

/// Where in the documented flow order the request is. A fault is handled
/// by the endpoint that was running when it happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    ProxyRequest,
    TargetRequest,
    TargetResponse,
    ProxyResponse,
}

impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Stage::ProxyRequest => "PROXY_REQ_FLOW",
            Stage::TargetRequest => "TARGET_REQ_FLOW",
            Stage::TargetResponse => "TARGET_RESP_FLOW",
            Stage::ProxyResponse => "PROXY_RESP_FLOW",
        }
    }

    pub fn in_target(self) -> bool {
        matches!(self, Stage::TargetRequest | Stage::TargetResponse)
    }
}

/// The fixed parts of a request in flight.
#[derive(Clone, Copy)]
pub struct Flight<'a> {
    pub env: &'a Arc<Environment>,
    pub proxy: &'a CompiledProxy,
    pub endpoint: &'a CompiledProxyEndpoint,
    pub runner: StepRunner<'a>,
}

/// The parts that change as the request moves on.
pub struct State {
    pub ctx: MessageContext,
    pub stage: Stage,
    /// The target endpoint chosen by the route rule, once one is.
    pub target: Option<usize>,
    /// Bodies being streamed instead of held in the context.
    pub bodies: Bodies,
}

impl State {
    pub fn enter(&mut self, stage: Stage) {
        self.stage = stage;
        self.ctx.set("gateway.flow.stage", stage.name());
    }
}

/// `api.timeout`: the pipeline may take this long and no longer.
async fn within(flight: Flight<'_>, state: &mut State) -> Result<(), Fault> {
    let Some(limit) = flight.endpoint.properties.api_timeout else {
        return pipeline(flight, state).await;
    };
    let timed = tokio::time::timeout(limit, pipeline(flight, state)).await;
    timed.unwrap_or_else(|_| Err(faults::gateway_timeout()))
}

pub async fn run(
    matched: Matched,
    request: Message,
    body: Option<BodyStream>,
    client: &ClientInfo,
) -> Handled {
    let mut state = State {
        ctx: variables::new_context(&matched, request, client),
        stage: Stage::ProxyRequest,
        target: None,
        bodies: Bodies {
            request: body,
            response: None,
        },
    };
    let flight = Flight {
        env: &matched.env,
        proxy: &matched.proxy,
        endpoint: &matched.proxy.proxy_endpoints[matched.endpoint],
        runner: StepRunner::new(matched.env.observer.as_ref()),
    };
    if let Err(raised) = within(flight, &mut state).await {
        state.bodies = Bodies::default();
        fault::handle(flight, &mut state, raised).await;
    }
    let body = state.bodies.response.take();
    let mut ctx = state.ctx;
    if ctx.response.status == 0 {
        ctx.response.status = 200;
    }
    gw_kit::apply_cors_response_headers(&mut ctx);
    Handled {
        response: ctx.response.clone(),
        body,
        after: Some(AfterSend::new(matched, ctx)),
    }
}

/// Apigee's flow order. Any fault leaves through `?` to fault handling.
async fn pipeline(flight: Flight<'_>, state: &mut State) -> Result<(), Fault> {
    let (env, flows) = (flight.env, &flight.endpoint.flows);
    state.enter(Stage::ProxyRequest);
    buffering::proxy_request(flight, state).await?;
    env.run_hook(&env.hooks.pre_proxy, &mut state.ctx).await?;
    let chosen = flows.select(&state.ctx);
    flows.request(flight.runner, chosen, &mut state.ctx).await?;
    if !skipping(&state.ctx) {
        let route = route::select(flight.endpoint, &mut state.ctx);
        forward::forward(flight, state, route).await?;
    }
    state.enter(Stage::ProxyResponse);
    state.ctx.in_response = true;
    buffering::proxy_response(flight, state).await?;
    flows
        .response(flight.runner, chosen, &mut state.ctx)
        .await?;
    env.run_hook(&env.hooks.post_proxy, &mut state.ctx).await
}
