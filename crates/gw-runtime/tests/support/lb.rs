//! Builders for load-balanced target endpoints.

use super::build::*;
use gw_bundle::TargetEndpoint;
use gw_core::Element;

pub fn server(name: &str) -> Element {
    with_attr(parent("Server", vec![]), "name", name)
}

pub fn fallback(name: &str) -> Element {
    with_attr(
        parent("Server", vec![node("IsFallback", "true")]),
        "name",
        name,
    )
}

pub fn weighted(name: &str, weight: u32) -> Element {
    let weight = node("Weight", &weight.to_string());
    with_attr(parent("Server", vec![weight]), "name", name)
}

/// A target endpoint named `default` with a `<LoadBalancer>` holding
/// `children`, plus any further connection elements in `extra`.
pub fn balanced(children: Vec<Element>, extra: Vec<Element>) -> TargetEndpoint {
    let mut elements = vec![parent("LoadBalancer", children)];
    elements.extend(extra);
    TargetEndpoint {
        name: "default".to_string(),
        connection: connection(elements),
        ..Default::default()
    }
}

pub fn tcp_monitor(interval_secs: u32) -> Element {
    let tcp = parent("TCPMonitor", vec![node("ConnectTimeoutInSec", "1")]);
    let interval = node("IntervalInSec", &interval_secs.to_string());
    parent(
        "HealthMonitor",
        vec![node("IsEnabled", "true"), interval, tcp],
    )
}

pub fn http_monitor(interval_secs: u32, path: &str, expect: u16) -> Element {
    let request = parent("Request", vec![node("Verb", "GET"), node("Path", path)]);
    let success = parent(
        "SuccessResponse",
        vec![node("ResponseCode", &expect.to_string())],
    );
    let http = parent("HTTPMonitor", vec![request, success]);
    let interval = node("IntervalInSec", &interval_secs.to_string());
    parent(
        "HealthMonitor",
        vec![node("IsEnabled", "true"), interval, http],
    )
}
