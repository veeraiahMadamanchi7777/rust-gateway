//! The error flow. The endpoint that was running handles the fault: a
//! proxy endpoint tries its fault rules bottom to top, a target endpoint
//! top to bottom; the first rule whose condition holds runs. The default
//! rule runs when none did, or always with `AlwaysEnforce`.

use super::exchange::{Flight, State};
use crate::deployment::compiled::{CompiledFaultRule, CompiledStep, FaultHandling};
use gw_core::{Fault, Message, MessageContext};

/// The response a fault produces before any fault rule shapes it: the
/// raiser's own response (RaiseFault) or the default error body.
pub fn response_for(fault: &Fault) -> Message {
    let mut response = match &fault.response {
        Some(own) => (**own).clone(),
        None => {
            let mut message = Message::response(fault.status);
            message.headers.set("content-type", "application/json");
            message.body = fault.default_body().into_bytes();
            message
        }
    };
    if response.status == 0 {
        response.status = fault.status;
    }
    if response.reason.is_empty() {
        let status = http::StatusCode::from_u16(response.status).ok();
        let reason = status
            .and_then(|s| s.canonical_reason())
            .unwrap_or_default();
        response.reason = reason.to_string();
    }
    response
}

/// Put the context into the error flow and set the documented variables.
fn enter_error_flow(ctx: &mut MessageContext, fault: Fault, state: &str) {
    ctx.set_response(response_for(&fault));
    ctx.in_response = true;
    ctx.set("fault.name", fault.name.as_str());
    ctx.set("error.message", fault.message.as_str());
    ctx.set("error.code", fault.code.as_str());
    ctx.set("error.status.code", ctx.response().status as i64);
    ctx.set("error.reason.phrase", ctx.response().reason.clone());
    ctx.set("error.content", ctx.response().content());
    ctx.set("error.state", state);
    ctx.fault = Some(fault);
}

fn first_match<'a>(
    handling: &'a FaultHandling,
    bottom_up: bool,
    ctx: &MessageContext,
) -> Option<&'a CompiledFaultRule> {
    let holds = |rule: &&CompiledFaultRule| rule.condition.as_ref().is_none_or(|c| c.evaluate(ctx));
    if bottom_up {
        handling.rules.iter().rev().find(holds)
    } else {
        handling.rules.iter().find(holds)
    }
}

/// Run a rule's steps. A fault raised inside it replaces the current one
/// and ends fault handling; returns false in that case.
async fn run_rule(
    flight: Flight<'_>,
    state: &mut State,
    name: &str,
    steps: &[CompiledStep],
) -> bool {
    flight.runner.enter(&mut state.ctx, name);
    match flight.runner.run(steps, &mut state.ctx).await {
        Ok(()) => true,
        Err(raised) => {
            enter_error_flow(&mut state.ctx, raised, state.stage.name());
            false
        }
    }
}

pub async fn handle(flight: Flight<'_>, state: &mut State, fault: Fault) {
    enter_error_flow(&mut state.ctx, fault, state.stage.name());
    let target = state.target.filter(|_| state.stage.in_target());
    let handling = match target {
        Some(index) => &flight.proxy.target_endpoints[index].faults,
        None => &flight.endpoint.faults,
    };
    let rule = first_match(handling, target.is_none(), &state.ctx);
    if let Some(rule) = rule {
        if !run_rule(flight, state, &rule.name, &rule.steps).await {
            return;
        }
    }
    if let Some(default) = &handling.default {
        if rule.is_none() || default.always_enforce {
            run_rule(flight, state, &default.name, &default.steps).await;
        }
    }
}
