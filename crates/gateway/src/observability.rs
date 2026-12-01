//! What a running gateway reports about itself: Prometheus metrics on the
//! management listener's `/metrics`, the access log, the analytics log and
//! the debug sessions' trace. All of it is observers and wrappers around the ports; the engine
//! knows nothing of it.

use crate::config::GatewayConfig;
use axum::http::header::CONTENT_TYPE;
use axum::routing::get;
use axum::Router;
use gw_runtime::observe::metrics::{stores, CountedLoader, CONTENT_TYPE as PROMETHEUS};
use gw_runtime::observe::{AnalyticsLog, LogSink, Metrics, MetricsObserver, StdoutSink};
use gw_runtime::{AccessLog, Observers, Ports, SnapshotLoader, TraceObserver};
use std::sync::Arc;

pub struct Observability {
    pub metrics: Arc<Metrics>,
    /// Where the access log and the analytics log write.
    pub sink: Arc<dyn LogSink>,
    /// What the management API's debug sessions record through.
    pub trace: Arc<TraceObserver>,
}

impl Default for Observability {
    fn default() -> Self {
        Observability::new(Arc::new(StdoutSink))
    }
}

impl Observability {
    pub fn new(sink: Arc<dyn LogSink>) -> Self {
        Observability {
            metrics: Arc::default(),
            sink,
            trace: Arc::default(),
        }
    }

    /// The observers the configuration asks for; metrics always.
    pub fn observers(&self, config: &GatewayConfig) -> Observers {
        let metrics = MetricsObserver::new(self.metrics.clone());
        let mut observers = Observers(vec![Arc::new(metrics), self.trace.clone()]);
        if config.access_log {
            observers
                .0
                .push(Arc::new(AccessLog::new(self.sink.clone())));
        }
        if config.analytics_log {
            observers
                .0
                .push(Arc::new(AnalyticsLog::new(self.sink.clone())));
        }
        observers
    }

    /// The ports with their failures counted.
    pub fn counted(&self, ports: Ports) -> Ports {
        let metrics = &self.metrics;
        Ports {
            entities: stores::entities(ports.entities, metrics),
            counters: stores::counters(ports.counters, metrics),
            cache: stores::cache(ports.cache, metrics),
            ..ports
        }
    }

    pub fn loader(&self, inner: Arc<dyn SnapshotLoader>) -> Arc<dyn SnapshotLoader> {
        Arc::new(CountedLoader::new(inner, self.metrics.clone()))
    }

    /// `GET /metrics`, to be merged outside the admin token check.
    pub fn routes(&self) -> Router {
        let metrics = self.metrics.clone();
        let page = move || {
            let body = metrics.render();
            async move { ([(CONTENT_TYPE, PROMETHEUS)], body) }
        };
        Router::new().route("/metrics", get(page))
    }
}
