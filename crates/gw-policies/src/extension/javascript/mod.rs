//! JavaScript: run a script with access to the flow, on QuickJS.
//!
//! Provided: `context.getVariable/setVariable/removeVariable`,
//! `context.flow`, `context.session` (for the one execution), `request`
//! and `response` (also as `context.proxyRequest` and friends) with
//! `headers`, `queryParams`, `content`/`body`, `method` and `status`,
//! `properties` and `print`. Not provided: `httpClient` and `crypto`.

mod bindings;
mod config;
mod engine;
mod message_ops;

use async_trait::async_trait;
use engine::{Script, ScriptError};
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::FaultDef;
use std::sync::Arc;

const SCRIPT_EXECUTION_FAILED: FaultDef = FaultDef::new(
    "steps.javascript.ScriptExecutionFailed",
    500,
    "Execution of {policy} failed with error: {0}",
);

pub struct JavaScript {
    name: String,
    script: Script,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    Ok(Arc::new(JavaScript {
        name: def.name.clone(),
        script: config::script(def)?,
    }))
}

#[async_trait]
impl Policy for JavaScript {
    /// The script runs to completion on the calling thread; `timeLimit`
    /// bounds how long that can take.
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let reason = match engine::run(&self.script, &self.name, ctx) {
            Ok(()) => return Ok(()),
            Err(ScriptError::TimeLimit) => format!(
                "Javascript runtime exceeded limit of {}ms",
                self.script.time_limit.as_millis()
            ),
            Err(ScriptError::Failed(error)) => format!("Javascript runtime error: \"{error}\""),
        };
        Err(SCRIPT_EXECUTION_FAILED.raise(ctx, &self.name, &[&reason]))
    }
}
