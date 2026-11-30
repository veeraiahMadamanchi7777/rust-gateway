//! One request from the first flow hook to the response for the client.

use super::skip::skipping;
use super::step_runner::StepRunner;
use super::{fault, forward, route, variables, AfterSend, ClientInfo, Handled};
use crate::deployment::compiled::{CompiledProxy, CompiledProxyEndpoint};
use crate::deployment::Environment;
use crate::router::Matched;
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
}

impl State {
    pub fn enter(&mut self, stage: Stage) {
        self.stage = stage;
        self.ctx.set("gateway.flow.stage", stage.name());
    }
}

pub async fn run(matched: Matched, request: Message, client: &ClientInfo) -> Handled {
    let mut state = State {
        ctx: variables::new_context(&matched, request, client),
        stage: Stage::ProxyRequest,
        target: None,
    };
    let flight = Flight {
        env: &matched.env,
        proxy: &matched.proxy,
        endpoint: &matched.proxy.proxy_endpoints[matched.endpoint],
        runner: StepRunner::new(matched.env.observer.as_ref()),
    };
    if let Err(raised) = pipeline(flight, &mut state).await {
        fault::handle(flight, &mut state, raised).await;
    }
    let mut ctx = state.ctx;
    if ctx.response.status == 0 {
        ctx.response.status = 200;
    }
    gw_kit::apply_cors_response_headers(&mut ctx);
    Handled {
        response: ctx.response.clone(),
        after: Some(AfterSend::new(matched, ctx)),
    }
}

/// Apigee's flow order. Any fault leaves through `?` to fault handling.
async fn pipeline(flight: Flight<'_>, state: &mut State) -> Result<(), Fault> {
    let (env, flows) = (flight.env, &flight.endpoint.flows);
    state.enter(Stage::ProxyRequest);
    env.run_hook(&env.hooks.pre_proxy, &mut state.ctx).await?;
    let chosen = flows.select(&state.ctx);
    flows.request(flight.runner, chosen, &mut state.ctx).await?;
    if !skipping(&state.ctx) {
        let route = route::select(flight.endpoint, &mut state.ctx);
        forward::forward(flight, state, route).await?;
    }
    state.enter(Stage::ProxyResponse);
    state.ctx.in_response = true;
    flows
        .response(flight.runner, chosen, &mut state.ctx)
        .await?;
    env.run_hook(&env.hooks.post_proxy, &mut state.ctx).await
}
