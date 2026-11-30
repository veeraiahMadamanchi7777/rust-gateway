//! The engine reports flows, steps and request ends to observers.

mod support;

use gw_runtime::observe::TraceKind;
use gw_runtime::{AccessLog, LogSink, Observers, TraceObserver};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use support::*;

#[derive(Default)]
struct Lines(Mutex<Vec<String>>);

impl LogSink for Lines {
    fn write(&self, line: &str) {
        self.0.lock().unwrap().push(line.to_string());
    }
}

async fn eventually<T>(mut read: impl FnMut() -> Option<T>) -> T {
    for _ in 0..100 {
        if let Some(value) = read() {
            return value;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("nothing was observed");
}

fn traced_proxy(backend: &Backend) -> gw_bundle::ApiProxy {
    proxy("t", "/t")
        .marks(&["ran", "skipped"])
        .policy(fail("fail", "Boom", 400))
        .endpoint(|e| {
            e.pre_flow.request = vec![step("ran"), step_if("skipped", "1 = 2")];
            e.flows = vec![flow(
                "fails",
                Some("proxy.pathsuffix = \"/fail\""),
                &["fail"],
                &[],
            )];
        })
        .target(target("default", &backend.url()))
        .build()
}

#[tokio::test]
async fn a_debug_session_records_flows_and_steps() {
    let backend = Backend::start("b").await;
    let trace = Arc::new(TraceObserver::default());
    let gw = start_with(
        spec(vec![traced_proxy(&backend)]),
        Default::default(),
        Some(trace.clone()),
    )
    .await;
    gw.get("/t").await; // before the session: not recorded
    trace.start_session("s1", Some("t"));

    gw.get("/t/fail").await;

    let transaction = eventually(|| trace.transactions("s1").pop()).await;
    assert_eq!(trace.transactions("s1").len(), 1);
    assert_eq!(
        (transaction.status, transaction.uri.as_str()),
        (400, "/t/fail")
    );
    let events: Vec<_> = transaction
        .events
        .iter()
        .map(|e| (e.kind, e.name.as_str()))
        .collect();
    let expected = [
        (TraceKind::FlowEntered, "PreFlow"),
        (TraceKind::StepExecuted, "ran"),
        (TraceKind::StepSkipped, "skipped"),
        (TraceKind::FlowEntered, "fails"),
        (TraceKind::StepFaulted, "fail"),
    ];
    assert_eq!(events, expected);
    assert_eq!(transaction.events[4].fault.as_deref(), Some("Boom"));
    assert_eq!(transaction.events[1].stage, "PROXY_REQ_FLOW");
    assert_eq!(trace.stop_session("s1").len(), 1);
}

#[tokio::test]
async fn the_access_log_writes_one_line_per_request() {
    let backend = Backend::start("b").await;
    let lines = Arc::new(Lines::default());
    let observers = Observers(vec![
        Arc::new(TraceObserver::default()),
        Arc::new(AccessLog::new(lines.clone())),
    ]);
    let gw = start_with(
        spec(vec![traced_proxy(&backend)]),
        Default::default(),
        Some(Arc::new(observers)),
    )
    .await;

    gw.get("/t/x?a=1").await;

    let line = eventually(|| lines.0.lock().unwrap().first().cloned()).await;
    assert!(
        line.starts_with("127.0.0.1 acme/test t \"GET /t/x?a=1\" 200 1 "),
        "{line}"
    );
    assert!(
        line.contains(&format!("target={}/x?a=1", backend.url())),
        "{line}"
    );
    assert!(line.ends_with("fault=-"), "{line}");
}
