//! MessageLogging: write a message built from flow variables to syslog,
//! a file or standard output.

mod destination;
mod timestamp;

use async_trait::async_trait;
use destination::{Destination, Syslog};
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Value, Variables};
use gw_expr::Template;
use gw_kit::{ElementReader, FaultDef};
use std::sync::Arc;
use std::time::SystemTime;

const INVALID_JSON_MESSAGE: FaultDef = FaultDef::new(
    "steps.messagelogging.InvalidJsonMessage",
    500,
    "MessageLogging[{policy}]: the message is not valid JSON: {0}",
);

pub struct MessageLogging {
    name: String,
    message: Template,
    /// `defaultVariableValue`: stands in for every unresolved variable.
    default_value: Option<String>,
    json: bool,
    /// Syslog priority: facility `user` with the severity of `<logLevel>`.
    priority: u8,
    destination: Destination,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let (sink, destination) = if let Some(syslog) = reader.child("Syslog") {
        (syslog, Destination::Syslog(Syslog::parse(syslog)?))
    } else if let Some(file) = reader.child("File") {
        (
            file,
            Destination::File(file.required("FileName")?.to_string()),
        )
    } else if let Some(stdout) = reader.child("Stdout") {
        (stdout, Destination::Stdout)
    } else if reader.child("CloudLogging").is_some() {
        return Err(reader.error("CloudLogging", "is not supported by this gateway"));
    } else {
        return Err(reader.error("Syslog", "or <File> or <Stdout> is required"));
    };
    let message = sink.child("Message");
    let attr = |name: &str| message.and_then(|m| m.attr(name));
    let severity = match reader
        .text("logLevel")
        .unwrap_or("INFO")
        .to_uppercase()
        .as_str()
    {
        "ALERT" => 1,
        "ERROR" => 3,
        "WARN" => 4,
        _ => 6,
    };
    Ok(Arc::new(MessageLogging {
        name: def.name.clone(),
        message: sink
            .template("Message")?
            .ok_or_else(|| sink.error("Message", "is required"))?,
        default_value: attr("defaultVariableValue").map(str::to_string),
        json: attr("contentType").is_some_and(|t| t.contains("json")),
        priority: 8 + severity,
        destination,
    }))
}

/// Flow variables with a stand-in value for the ones that are not set.
struct WithDefault<'a> {
    inner: &'a MessageContext,
    default: &'a str,
}

impl Variables for WithDefault<'_> {
    fn get(&self, name: &str) -> Option<Value> {
        let found = self.inner.get(name).filter(|v| !v.is_null());
        found.or_else(|| Some(Value::from(self.default)))
    }
}

#[async_trait]
impl Policy for MessageLogging {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let message = match &self.default_value {
            Some(default) => self.message.render(&WithDefault {
                inner: ctx,
                default,
            }),
            None => self.message.render(ctx),
        };
        if self.json {
            if let Err(e) = serde_json::from_str::<serde_json::Value>(&message) {
                return Err(INVALID_JSON_MESSAGE.raise(ctx, &self.name, &[&e.to_string()]));
            }
        }
        let now = ctx
            .services()
            .map_or_else(|_| SystemTime::now(), |s| s.clock.now());
        // As in Apigee, a log that cannot be written does not fail the call.
        let _ = self.destination.write(&message, self.priority, now).await;
        Ok(())
    }
}
