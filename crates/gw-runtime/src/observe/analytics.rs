//! One JSON record per finished request, with the fields Apigee
//! analytics records, named as its analytics reference names them
//! (dimensions such as `apiproxy` and `developer_app`, metrics such as
//! `total_response_time`). Times are in milliseconds, measured from the
//! moment the request's headers were read. `fault_name` is this gateway's
//! addition. `target_ip` is not written: the HTTP client port does not
//! report the backend's address.

use super::access_log::LogSink;
use super::text;
use super::timing::{Flights, Summary};
use gw_core::{FlowObserver, MessageContext};
use serde_json::{json, Map, Value};
use std::sync::Arc;
use std::time::Duration;

/// What Apigee analytics shows for a dimension with no value.
const NOT_SET: &str = "(not set)";

/// Record field and the flow variable it is read from.
const DIMENSIONS: [(&str, &str); 15] = [
    ("organization", "organization.name"),
    ("environment", "environment.name"),
    ("apiproxy", "apiproxy.name"),
    ("apiproxy_revision", "apiproxy.revision"),
    ("proxy_basepath", "proxy.basepath"),
    ("proxy_pathsuffix", "proxy.pathsuffix"),
    ("api_product", "apiproduct.name"),
    ("developer_app", "developer.app.name"),
    ("developer_email", "developer.email"),
    ("developer", "developer.id"),
    ("client_id", "client_id"),
    ("target", "target.name"),
    ("target_url", "target.url"),
    ("target_ip", "target.ip"),
    ("client_ip", "client.ip"),
];

pub struct AnalyticsLog {
    sink: Arc<dyn LogSink>,
    flights: Flights,
}

impl AnalyticsLog {
    pub fn new(sink: Arc<dyn LogSink>) -> Self {
        AnalyticsLog {
            sink,
            flights: Flights::default(),
        }
    }
}

fn millis(time: Duration) -> Value {
    json!(time.as_millis() as u64)
}

fn dimensions(ctx: &MessageContext, record: &mut Map<String, Value>) {
    for (field, variable) in DIMENSIONS {
        let value = Some(text(ctx, variable)).filter(|v| !v.is_empty());
        record.insert(field.into(), json!(value.as_deref().unwrap_or(NOT_SET)));
    }
}

fn timings(times: &Summary, record: &mut Map<String, Value>) {
    let mut put = |name: &str, value: Duration| record.insert(name.into(), millis(value));
    put("total_response_time", times.total);
    put("target_response_time", times.target.unwrap_or_default());
    put("request_processing_latency", times.request_processing);
    put("response_processing_latency", times.response_processing);
}

/// The target dimensions: the host of the URL the request was sent to,
/// and the status the backend returned (null when it was never reached).
fn target(ctx: &MessageContext, times: &Summary, record: &mut Map<String, Value>) {
    let url = text(ctx, "target.url");
    let host = url.parse::<http::Uri>().ok();
    let host = host.as_ref().and_then(http::Uri::host).unwrap_or(NOT_SET);
    record.insert("target_host".into(), json!(host));
    record.insert("target_response_code".into(), json!(times.target_status));
}

fn record(ctx: &MessageContext, times: &Summary) -> Map<String, Value> {
    let mut record = Map::new();
    dimensions(ctx, &mut record);
    timings(times, &mut record);
    target(ctx, times, &mut record);
    let fault = ctx.fault.as_ref();
    let code = fault.map_or(NOT_SET, |f| f.code.as_str());
    let flow = fault.map(|_| text(ctx, "current.flow.name"));
    let mut put = |name: &str, value: Value| record.insert(name.into(), value);
    put("message_id", json!(text(ctx, "messageid")));
    let received = text(ctx, "client.received.start.timestamp");
    put(
        "client_received_start_timestamp",
        json!(received.parse::<u64>().ok()),
    );
    put("request_verb", json!(ctx.request.verb));
    put("request_uri", json!(ctx.request.uri()));
    put("response_status_code", json!(ctx.response().status));
    put("is_error", json!(fault.is_some() as u8));
    put("ax_edge_execution_fault_code", json!(code));
    put(
        "ax_execution_fault_flow_name",
        json!(flow.as_deref().unwrap_or(NOT_SET)),
    );
    put(
        "fault_name",
        json!(fault.map_or(NOT_SET, |f| f.name.as_str())),
    );
    record
}

impl FlowObserver for AnalyticsLog {
    fn request_started(&self, ctx: &MessageContext) {
        self.flights.tick(ctx);
    }

    fn target_started(&self, ctx: &MessageContext, _target: &str) {
        self.flights.target_sent(ctx);
    }

    fn target_responded(&self, ctx: &MessageContext, _target: &str) {
        self.flights.target_answered(ctx);
    }

    fn flow_entered(&self, ctx: &MessageContext, _flow: &str) {
        self.flights.tick(ctx);
    }

    fn step_finished(&self, ctx: &MessageContext, _policy: &str, _: Result<(), &gw_core::Fault>) {
        self.flights.tick(ctx);
    }

    fn request_finished(&self, ctx: &MessageContext) {
        let times = self.flights.finish(ctx).unwrap_or_default();
        self.sink
            .write(&Value::Object(record(ctx, &times)).to_string());
    }
}
