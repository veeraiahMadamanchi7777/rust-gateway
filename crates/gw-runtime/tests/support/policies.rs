//! Tiny policies for the tests, registered like real ones.

use async_trait::async_trait;
use gw_core::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub fn registry() -> PolicyRegistry {
    let mut registry = PolicyRegistry::default();
    registry.register("Mark", |d| Ok(Arc::new(Mark(d.name.clone()))));
    registry.register("Fail", |d| Ok(Arc::new(Fail(d.config.clone()))));
    registry.register("Show", |d| Ok(Arc::new(Show(d.config.clone()))));
    registry.register("Record", |d| Ok(Arc::new(Record(d.config.clone()))));
    registry.register("Call", |d| Ok(Arc::new(Call(d.config.clone()))));
    registry.register("Set", |d| Ok(Arc::new(Set(d.config.clone()))));
    registry.register("Broken", |d| {
        Err(ConfigError::new(&d.name, "broken on purpose"))
    });
    registry.on_response(cors_headers);
    registry
}

/// What the CORS policy family registers: the decided origin goes on
/// every response. The runtime's tests cannot use `gw-policies`.
fn cors_headers(ctx: &mut MessageContext) {
    let origin = ctx.get("cross_origin_resource_sharing.allow.origin");
    if let Some(origin) = origin.map(|v| v.to_string()) {
        ctx.response_mut()
            .headers
            .set("Access-Control-Allow-Origin", &origin);
    }
}

fn text(config: &Element, child: &str) -> String {
    config.child_text(child).unwrap_or_default().to_string()
}

struct Mark(String);

#[async_trait]
impl Policy for Mark {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let mut marks = ctx.get("marks").map(|v| v.to_string()).unwrap_or_default();
        if !marks.is_empty() {
            marks.push(',');
        }
        marks.push_str(&self.0);
        ctx.request.headers.set("x-marks", &marks);
        ctx.response_mut().headers.set("x-marks", &marks);
        ctx.set("marks", marks);
        Ok(())
    }
}

struct Fail(Element);

#[async_trait]
impl Policy for Fail {
    async fn execute(&self, _ctx: &mut MessageContext) -> Result<(), Fault> {
        let name = text(&self.0, "Name");
        let status = text(&self.0, "Status").parse().unwrap_or(500);
        let mut fault = Fault::new(&name, &format!("test.{name}"), status, "it failed");
        if let Some(body) = self.0.child_text("Body") {
            let mut response = Message::response(status);
            response.body = body.as_bytes().to_vec();
            fault.response = Some(Box::new(response));
        }
        Err(fault)
    }
}

struct Show(Element);

#[async_trait]
impl Policy for Show {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        for var in self.0.children_named("Var") {
            let value = ctx.get(&var.text).map(|v| v.to_string());
            let value = value.unwrap_or_else(|| "(unset)".to_string());
            ctx.response_mut()
                .headers
                .set(&format!("x-var-{}", var.text), &value);
        }
        Ok(())
    }
}

fn log() -> &'static Mutex<HashMap<String, Vec<String>>> {
    static LOG: OnceLock<Mutex<HashMap<String, Vec<String>>>> = OnceLock::new();
    LOG.get_or_init(Mutex::default)
}

/// What `Record` policies with this key have written so far.
pub fn recorded(key: &str) -> Vec<String> {
    log().lock().unwrap().get(key).cloned().unwrap_or_default()
}

struct Record(Element);

#[async_trait]
impl Policy for Record {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let status = ctx.response().status;
        let entry = format!("{}:{status}", text(&self.0, "Name"));
        let mut log = log().lock().unwrap();
        log.entry(text(&self.0, "Key")).or_default().push(entry);
        Ok(())
    }
}

struct Call(Element);

#[async_trait]
impl Policy for Call {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let flows = ctx.services()?.flows.clone();
        flows.invoke(&text(&self.0, "SharedFlow"), ctx).await
    }
}

struct Set(Element);

#[async_trait]
impl Policy for Set {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        ctx.set(&text(&self.0, "Var"), text(&self.0, "Value"));
        Ok(())
    }
}
