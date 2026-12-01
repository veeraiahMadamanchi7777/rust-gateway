//! Observers: the engine reports to them and contains no logging itself.

mod access_log;
mod analytics;
pub mod metrics;
mod timing;
mod trace;

pub use access_log::{AccessLog, LogSink, StdoutSink};
pub use analytics::AnalyticsLog;
pub use metrics::{Metrics, MetricsObserver};
pub use trace::{TraceEvent, TraceKind, TraceObserver, Transaction};

use gw_core::{Fault, FlowObserver, MessageContext};
use std::sync::Arc;

/// Observes nothing.
pub struct NoObserver;

impl FlowObserver for NoObserver {}

/// Passes every event to several observers, in order.
#[derive(Default)]
pub struct Observers(pub Vec<Arc<dyn FlowObserver>>);

impl FlowObserver for Observers {
    fn flow_entered(&self, ctx: &MessageContext, flow: &str) {
        self.0.iter().for_each(|o| o.flow_entered(ctx, flow));
    }

    fn step_skipped(&self, ctx: &MessageContext, policy: &str) {
        self.0.iter().for_each(|o| o.step_skipped(ctx, policy));
    }

    fn step_finished(&self, ctx: &MessageContext, policy: &str, result: Result<(), &Fault>) {
        self.0
            .iter()
            .for_each(|o| o.step_finished(ctx, policy, result));
    }

    fn request_finished(&self, ctx: &MessageContext) {
        self.0.iter().for_each(|o| o.request_finished(ctx));
    }
}

pub(crate) fn text(ctx: &MessageContext, variable: &str) -> String {
    use gw_core::Variables;
    ctx.get(variable).map(|v| v.to_string()).unwrap_or_default()
}
