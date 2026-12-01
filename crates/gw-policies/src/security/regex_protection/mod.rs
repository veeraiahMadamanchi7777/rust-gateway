//! RegularExpressionProtection: screens parts of a message against
//! regular expressions and rejects the message when one matches.
//!
//! From the reference page: the elements and their defaults, the fault
//! names and messages, the deployment errors and the
//! `regularexpressionprotection.<policy>.failed` variable. Not on the
//! page, and so assumed: the `steps.regexprotection` code prefix and the
//! statuses (see `faults.rs`).

mod config;
mod faults;
mod inputs;
mod json;
mod patterns;
mod xml;

use async_trait::async_trait;
use config::{Check, RegexConfig};
use faults::{Failure, FAMILY, NON_MESSAGE_VARIABLE, SOURCE_NOT_AVAILABLE, THREAT_DETECTED};
use gw_core::{ConfigError, Fault, Message, MessageContext, Policy, PolicyDef};
use gw_kit::{variable_text, MessageRef, ResponseFrom};
use std::sync::Arc;

struct RegexProtection(RegexConfig);

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    Ok(Arc::new(RegexProtection(config::read(def)?)))
}

impl RegexProtection {
    /// A threat is a value that any one of the check's patterns matches.
    fn screen(
        &self,
        ctx: &MessageContext,
        message: &Message,
        check: &Check,
    ) -> Result<(), Failure> {
        for input in inputs::inputs(&self.0, ctx, message, &check.target)? {
            if let Some(pattern) = check.patterns.iter().find(|p| p.is_match(&input)) {
                let args = [check.target.label(), pattern.as_str(), &input];
                return Err(Failure::new(THREAT_DETECTED, &args));
            }
        }
        Ok(())
    }
}

#[async_trait]
impl Policy for RegexProtection {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let config = &self.0;
        let source = config.source.as_str();
        let found = match MessageRef::parse_exact(source).read(ctx, ResponseFrom::ResponseFlow) {
            Some(message) => {
                let mut checks = config.checks.iter();
                checks.try_for_each(|check| self.screen(ctx, message, check))
            }
            None if variable_text(ctx, source).is_some() => {
                Err(Failure::new(NON_MESSAGE_VARIABLE, &[source]))
            }
            None => Err(Failure::new(SOURCE_NOT_AVAILABLE, &[source, &config.name])),
        };
        found.map_err(|failure| {
            let args: Vec<&str> = failure.args.iter().map(String::as_str).collect();
            failure.spec.fail(ctx, FAMILY, &config.name, &args)
        })
    }
}
