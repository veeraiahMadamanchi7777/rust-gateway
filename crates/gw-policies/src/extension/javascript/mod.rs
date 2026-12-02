//! JavaScript: run a script with access to the flow, on QuickJS.
//!
//! The object model (`prelude/`): `context` (`getVariable`, `setVariable`,
//! `removeVariable`, `flow`, `session`, `proxyRequest` and friends),
//! `request` and `response` (`headers`, `queryParams`, `content`/`body`
//! with `asJSON`, `asXML` and `asForm`, `method`, `url`, `status`),
//! `properties`, `print`, `crypto` (hashes and `dateFormat`) and
//! `httpClient` with `Request`.
//!
//! A policy's scripts are checked when the bundle is deployed and
//! compiled once per engine; engines are kept per worker thread and
//! reused across requests (`engine.rs`).

mod check;
mod config;
mod crypto_ops;
mod engine;
mod error;
mod host;
mod http_calls;
mod message_ops;
mod program;
mod variables;
mod xml_ops;

pub use engine::engines_on_this_thread;

use async_trait::async_trait;
use engine::ScriptError;
use error::Thrown;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_domain::entities::TlsStores;
use gw_domain::SslInfo;
use gw_kit::FaultSpec;
use http_calls::CalloutTls;
use program::Program;
use std::sync::Arc;

const SCRIPT_EXECUTION_FAILED: FaultSpec = FaultSpec::from_code(
    "steps.javascript.ScriptExecutionFailed",
    500,
    "Execution of {policy} failed with error: {0}",
);
const SCRIPT_EXECUTION_FAILED_LINE_NUMBER: FaultSpec = FaultSpec::from_code(
    "steps.javascript.ScriptExecutionFailedLineNumber",
    500,
    "Execution of {policy} failed on line {0} with error: {1}",
);
const SCRIPT_SECURITY_ERROR: FaultSpec = FaultSpec::from_code(
    "steps.javascript.ScriptSecurityError",
    500,
    "Execution of {policy} failed with error: {0}",
);

pub struct JavaScript {
    name: String,
    program: Program,
    /// `<SSLInfo>`: TLS for every `httpClient` call to an `https` URL.
    ssl: Option<SslInfo>,
    /// Engines built for this policy are dropped when it is.
    alive: Arc<()>,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    Ok(Arc::new(JavaScript {
        name: def.name.clone(),
        program: config::program(def)?,
        ssl: config::ssl_info(def)?,
        alive: Arc::new(()),
    }))
}

impl JavaScript {
    /// The `<SSLInfo>` options resolved against the environment's keystores,
    /// truststores and references as they are now.
    async fn callout_tls(&self, ctx: &MessageContext) -> CalloutTls {
        let Some(info) = self.ssl.as_ref().filter(|info| info.enabled(ctx, true)) else {
            return Ok(None);
        };
        let services = ctx.services().map_err(|e| e.message)?;
        let (org, env) = (&services.organization, &services.environment);
        let stores = TlsStores::load(services.entities.as_ref(), org, env).await;
        let stores = stores.map_err(|e| format!("keystores: {e}"))?;
        info.resolve(ctx, &stores).map(Some)
    }

    /// The fault for what a script threw. An error of the script's own
    /// code is `ScriptExecutionFailed`; an error raised by the object
    /// model carries the line of the call that caused it.
    fn fault(&self, ctx: &mut MessageContext, thrown: Thrown) -> Fault {
        let place = thrown.line.and_then(|line| self.program.locate(line));
        if thrown.security {
            return SCRIPT_SECURITY_ERROR.raise(ctx, &self.name, &[&thrown.message]);
        }
        if let (true, Some((_, line))) = (thrown.host, place) {
            let fault = SCRIPT_EXECUTION_FAILED_LINE_NUMBER;
            return fault.raise(ctx, &self.name, &[&line.to_string(), &thrown.message]);
        }
        let place = place.map_or(String::new(), |(file, line)| format!(" ({file}:{line})"));
        let reason = match &thrown.name {
            Some(name) => format!(
                "Javascript runtime error: \"{name}: {}.{place}\"",
                thrown.message
            ),
            None => format!("Exception thrown from JavaScript : {}", thrown.message),
        };
        SCRIPT_EXECUTION_FAILED.raise(ctx, &self.name, &[&reason])
    }
}

#[async_trait]
impl Policy for JavaScript {
    /// The script runs to completion on the calling thread; `timeLimit`
    /// bounds how long that can take, waits for `httpClient` included.
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let tls = self.callout_tls(ctx).await;
        match engine::run(&self.program, (&self.name, &self.alive, tls), ctx) {
            Ok(()) => Ok(()),
            Err(ScriptError::TimeLimit) => {
                let limit = self.program.time_limit.as_millis();
                let reason = format!("Javascript runtime exceeded limit of {limit}ms");
                Err(SCRIPT_EXECUTION_FAILED.raise(ctx, &self.name, &[&reason]))
            }
            Err(ScriptError::Thrown(thrown)) => Err(self.fault(ctx, thrown)),
        }
    }
}
