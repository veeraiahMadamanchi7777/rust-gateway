//! Prometheus metrics. The numbers come from three places, none of them
//! the engine: a flow observer ([`MetricsObserver`]), wrappers around the
//! storage ports that count their errors ([`stores`]) and a wrapper
//! around the snapshot loader that counts reloads ([`CountedLoader`]).

mod loader;
mod observer;
mod render;
mod series;
pub mod stores;

pub use loader::CountedLoader;
pub use observer::MetricsObserver;
pub use render::CONTENT_TYPE;

use series::{Counter, Family, Gauge, Histogram};

/// A metric's name, help text and label names.
type Spec = (&'static str, &'static str, &'static [&'static str]);

const BY_PROXY: &[&str] = &["environment", "proxy"];
const REQUESTS: Spec = (
    "gateway_requests_total",
    "Requests answered, by proxy and response status.",
    &["environment", "proxy", "status"],
);
const REQUEST_SECONDS: Spec = (
    "gateway_request_duration_seconds",
    "Time from a request's first flow to the end of its last, by proxy.",
    BY_PROXY,
);
const POLICY_RUNS: Spec = (
    "gateway_policy_executions_total",
    "Policy steps executed, by proxy, policy and result (ok or fault).",
    &["environment", "proxy", "policy", "result"],
);
const POLICY_SECONDS: Spec = (
    "gateway_policy_duration_seconds",
    "Time a policy step took, by proxy and policy.",
    &["environment", "proxy", "policy"],
);
const TARGET_SECONDS: Spec = (
    "gateway_target_duration_seconds",
    "Time the backend took to answer, by proxy and target endpoint.",
    &["environment", "proxy", "target"],
);
const FAULTS: Spec = (
    "gateway_faults_total",
    "Requests that ended in a fault, by proxy and fault name.",
    &["environment", "proxy", "fault"],
);
const RELOADS: Spec = (
    "gateway_snapshot_reloads_total",
    "Deployment snapshot loads, by result (ok or error).",
    &["result"],
);
const STORE_ERRORS: Spec = (
    "gateway_store_errors_total",
    "Failed calls to a store, by store (entities, counters, cache).",
    &["store"],
);

fn family<T: Default>((name, help, labels): Spec) -> Family<T> {
    Family::new(name, help, labels)
}

pub struct Metrics {
    requests: Family<Counter>,
    request_seconds: Family<Histogram>,
    policy_runs: Family<Counter>,
    policy_seconds: Family<Histogram>,
    target_seconds: Family<Histogram>,
    faults: Family<Counter>,
    in_flight: Gauge,
    reloads: Family<Counter>,
    store_errors: Family<Counter>,
}

impl Default for Metrics {
    fn default() -> Self {
        let metrics = Metrics {
            requests: family(REQUESTS),
            request_seconds: family(REQUEST_SECONDS),
            policy_runs: family(POLICY_RUNS),
            policy_seconds: family(POLICY_SECONDS),
            target_seconds: family(TARGET_SECONDS),
            faults: family(FAULTS),
            in_flight: Gauge::default(),
            reloads: family(RELOADS),
            store_errors: family(STORE_ERRORS),
        };
        // Present from the start, so a dashboard sees zero, not nothing.
        metrics.reloads.with(&["ok"]);
        for store in ["entities", "counters", "cache"] {
            metrics.store_errors.with(&[store]);
        }
        metrics
    }
}

impl Metrics {
    pub fn store_error(&self, store: &str) {
        self.store_errors.with(&[store]).inc();
    }

    pub fn reload(&self, ok: bool) {
        let result = if ok { "ok" } else { "error" };
        self.reloads.with(&[result]).inc();
    }

    /// Every metric in the Prometheus text format.
    pub fn render(&self) -> String {
        let mut out = String::new();
        render::counters(&mut out, &self.requests);
        render::histograms(&mut out, &self.request_seconds);
        render::counters(&mut out, &self.policy_runs);
        render::histograms(&mut out, &self.policy_seconds);
        render::histograms(&mut out, &self.target_seconds);
        render::counters(&mut out, &self.faults);
        let name = "gateway_requests_in_flight";
        render::header(&mut out, name, "Requests being processed now.", "gauge");
        out.push_str(&format!("{name} {}\n", self.in_flight.get()));
        render::counters(&mut out, &self.reloads);
        render::counters(&mut out, &self.store_errors);
        out
    }
}
