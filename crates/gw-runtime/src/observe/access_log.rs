use super::text;
use gw_core::{FlowObserver, MessageContext, Value, Variables};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

/// Where access log lines go.
pub trait LogSink: Send + Sync {
    fn write(&self, line: &str);
}

pub struct StdoutSink;

impl LogSink for StdoutSink {
    fn write(&self, line: &str) {
        println!("{line}");
    }
}

/// Writes one line per finished request:
/// `client org/env proxy "VERB uri" status bytes millis messageid target fault`.
pub struct AccessLog {
    sink: Arc<dyn LogSink>,
}

impl AccessLog {
    pub fn new(sink: Arc<dyn LogSink>) -> Self {
        AccessLog { sink }
    }
}

fn or_dash(value: String) -> String {
    if value.is_empty() {
        "-".to_string()
    } else {
        value
    }
}

fn elapsed_millis(ctx: &MessageContext) -> i64 {
    let Some(Value::Int(started)) = ctx.get("system.timestamp") else {
        return 0;
    };
    let now = match ctx.services() {
        Ok(services) => services.clock.now(),
        Err(_) => std::time::SystemTime::now(),
    };
    let now = now.duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64);
    (now.unwrap_or(started) - started).max(0)
}

impl FlowObserver for AccessLog {
    fn request_finished(&self, ctx: &MessageContext) {
        let line = format!(
            "{} {}/{} {} \"{} {}\" {} {} {}ms {} target={} fault={}",
            or_dash(text(ctx, "client.ip")),
            text(ctx, "organization.name"),
            text(ctx, "environment.name"),
            text(ctx, "apiproxy.name"),
            ctx.request.verb,
            ctx.request.uri(),
            ctx.response().status,
            ctx.response().body.len(),
            elapsed_millis(ctx),
            text(ctx, "messageid"),
            or_dash(text(ctx, "target.url")),
            or_dash(text(ctx, "fault.name")),
        );
        self.sink.write(&line);
    }
}
