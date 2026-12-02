//! MessageLogging: write a message built from flow variables to syslog
//! (UDP, TCP or TLS), a file or standard output. The message is put in a
//! buffer and written in the background, so logging never delays or fails
//! the request.

mod delivery;
mod destination;
mod syslog;
mod tls;
mod transport;

pub use tls::trust_also;

use async_trait::async_trait;
use delivery::Buffer;
use destination::Destination;
use gw_core::ports::TlsOptions;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Value, Variables};
use gw_domain::entities::TlsStores;
use gw_expr::Template;
use gw_kit::{ElementReader, FaultSpec};
use std::sync::Arc;
use std::time::SystemTime;
use tokio::sync::OnceCell;

/// The TLS options of `<SSLInfo>` resolved against the environment's
/// keystores, or why they could not be (reported when a line is written).
pub(crate) type TlsSetup = Result<Option<TlsOptions>, String>;

const INVALID_JSON_MESSAGE: FaultSpec = FaultSpec::from_code(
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
    destination: Arc<Destination>,
    /// Resolved once, by the first request that logs.
    tls: OnceCell<Arc<TlsSetup>>,
    buffer: Buffer,
}

/// The syslog severity of a `<logLevel>`: INFO unless given.
fn severity(reader: ElementReader<'_>) -> Result<u8, ConfigError> {
    let level = reader.text("logLevel").unwrap_or("INFO");
    match level.to_uppercase().as_str() {
        "ALERT" => Ok(1),
        "ERROR" => Ok(3),
        "WARN" => Ok(4),
        "INFO" => Ok(6),
        _ => {
            let problem = format!("must be INFO, ALERT, WARN or ERROR, found `{level}`");
            Err(reader.error("logLevel", &problem))
        }
    }
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let (sink, destination) = Destination::parse(reader)?;
    let destination = Arc::new(destination);
    let message = sink.child("Message");
    let attr = |name: &str| message.and_then(|m| m.attr(name));
    Ok(Arc::new(MessageLogging {
        name: def.name.clone(),
        message: sink
            .template("Message")?
            .ok_or_else(|| sink.error("Message", "is required"))?,
        default_value: attr("defaultVariableValue").map(str::to_string),
        json: attr("contentType").is_some_and(|t| t.contains("json")),
        priority: 8 + severity(reader)?,
        buffer: Buffer::new(&def.name, destination.clone()),
        destination,
        tls: OnceCell::new(),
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
                ctx.set("messagelogging.failed", true);
                return Err(INVALID_JSON_MESSAGE.raise(ctx, &self.name, &[&e.to_string()]));
            }
        }
        let now = ctx
            .services()
            .map_or_else(|_| SystemTime::now(), |s| s.clock.now());
        let line = self.destination.frame(&message, self.priority, now);
        // Written in the background: a log that cannot be written does not
        // fail or delay the call.
        let tls = self.tls.get_or_init(|| self.resolve_tls(ctx)).await.clone();
        self.buffer.push(line, || tls);
        Ok(())
    }
}

impl MessageLogging {
    /// The key store, alias and trust store of `<SSLInfo>`, read from the
    /// environment's records with this request's variables.
    async fn resolve_tls(&self, ctx: &MessageContext) -> Arc<TlsSetup> {
        let Destination::Syslog(syslog) = self.destination.as_ref() else {
            return Arc::new(Ok(None));
        };
        let (Some(info), Ok(services)) = (&syslog.ssl, ctx.services()) else {
            return Arc::new(Ok(None));
        };
        let (org, env) = (&services.organization, &services.environment);
        let stores = TlsStores::load(services.entities.as_ref(), org, env).await;
        let stores = stores.map_err(|e| format!("keystores: {e}"));
        Arc::new(
            stores
                .and_then(|stores| info.resolve(ctx, &stores))
                .map(Some),
        )
    }
}
