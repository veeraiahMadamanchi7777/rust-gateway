use super::Metrics;
use crate::observe::text;
use crate::observe::timing::{Flights, Tick};
use gw_core::{Fault, FlowObserver, MessageContext};
use std::sync::Arc;

/// Feeds [`Metrics`] from the engine's events.
pub struct MetricsObserver {
    metrics: Arc<Metrics>,
    flights: Flights,
}

impl MetricsObserver {
    pub fn new(metrics: Arc<Metrics>) -> Self {
        MetricsObserver {
            metrics,
            flights: Flights::default(),
        }
    }

    /// Note the event; count the request when it is new and the backend
    /// call when this event follows its answer.
    fn tick(&self, ctx: &MessageContext) -> Tick {
        let tick = self.flights.tick(ctx);
        if tick.first {
            self.metrics.in_flight.add(1);
        }
        if let Some(took) = tick.target {
            let (env, proxy) = names(ctx);
            let target = text(ctx, "target.name");
            let series = self.metrics.target_seconds.with(&[&env, &proxy, &target]);
            series.observe(took);
        }
        tick
    }
}

fn names(ctx: &MessageContext) -> (String, String) {
    (text(ctx, "environment.name"), text(ctx, "apiproxy.name"))
}

impl FlowObserver for MetricsObserver {
    fn flow_entered(&self, ctx: &MessageContext, _flow: &str) {
        self.tick(ctx);
    }

    fn step_skipped(&self, ctx: &MessageContext, _policy: &str) {
        self.tick(ctx);
    }

    fn step_finished(&self, ctx: &MessageContext, policy: &str, result: Result<(), &Fault>) {
        let tick = self.tick(ctx);
        let (env, proxy) = names(ctx);
        let result = if result.is_ok() { "ok" } else { "fault" };
        let runs = &self.metrics.policy_runs;
        runs.with(&[&env, &proxy, policy, result]).inc();
        let seconds = &self.metrics.policy_seconds;
        seconds.with(&[&env, &proxy, policy]).observe(tick.elapsed);
    }

    fn request_finished(&self, ctx: &MessageContext) {
        let Some(times) = self.flights.finish(ctx) else {
            return;
        };
        let metrics = &self.metrics;
        metrics.in_flight.add(-1);
        let (env, proxy) = names(ctx);
        let status = ctx.response.status.to_string();
        metrics.requests.with(&[&env, &proxy, &status]).inc();
        let seconds = metrics.request_seconds.with(&[&env, &proxy]);
        seconds.observe(times.total);
        if let Some(fault) = &ctx.fault {
            metrics.faults.with(&[&env, &proxy, &fault.name]).inc();
        }
    }
}
