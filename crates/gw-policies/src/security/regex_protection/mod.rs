//! RegularExpressionProtection: screens parts of a message against
//! regular expressions and rejects the message when one matches.
//!
//! The reference page lists fault names and messages but neither the
//! code prefix nor the status; `steps.regexprotection` with 400 for a
//! detected threat and 500 otherwise is what Apigee returns.

mod config;

use async_trait::async_trait;
use config::{Check, RegexConfig, Target};
use gw_core::{ConfigError, Fault, Message, MessageContext, Policy, PolicyDef};
use gw_kit::{form_params, source_message, variable_text, FaultSpec};
use std::sync::Arc;

gw_kit::fault_catalog! { "steps.regexprotection" =>
    THREAT_DETECTED: ThreatDetected, 400, "Regular Expression Threat Detected in {0}: regex: {1} input: {2}";
    EXECUTION_FAILED: ExecutionFailed, 500, "Failed to execute the RegularExpressionProtection StepDefinition {0}. Reason: {1}";
    NON_MESSAGE_VARIABLE: NonMessageVariable, 500, "Variable {0} does not resolve to a Message";
    SOURCE_NOT_AVAILABLE: SourceMessageNotAvailable, 500, "{0} message is not available for RegularExpressionProtection StepDefinition {1}";
    VARIABLE_RESOLUTION_FAILED: VariableResolutionFailed, 500, "Failed to resolve variable {0}";
}

const FAMILY: &str = "regularexpressionprotection";

struct RegexProtection(RegexConfig);

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    Ok(Arc::new(RegexProtection(config::read(def)?)))
}

/// What a check screens, or the fault that getting it raised.
type Inputs = Result<Vec<String>, (FaultSpec, Vec<String>)>;

fn json_strings(message: &Message, path: &gw_kit::JsonPath) -> Inputs {
    if message.body.is_empty() {
        return Ok(Vec::new());
    }
    let document: serde_json::Value = serde_json::from_slice(&message.body)
        .map_err(|e| (EXECUTION_FAILED, vec![String::new(), e.to_string()]))?;
    let text = |value: &serde_json::Value| match value {
        serde_json::Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    Ok(path.select(&document).into_iter().map(text).collect())
}

impl RegexProtection {
    fn inputs(&self, ctx: &MessageContext, message: &Message, target: &Target) -> Inputs {
        let named = |pairs: Vec<(String, String)>, name: &str| {
            pairs
                .into_iter()
                .filter(|(n, _)| n == name)
                .map(|(_, v)| v)
                .collect()
        };
        Ok(match target {
            Target::UriPath => vec![message.path.clone()],
            Target::QueryParam(name) => named(message.query.clone(), name),
            Target::Header(name) => message
                .headers
                .get_all(name)
                .into_iter()
                .map(str::to_string)
                .collect(),
            Target::FormParam(name) => named(form_params(message), name),
            Target::JsonPath(path) => return json_strings(message, path),
            Target::Variable(name) => match variable_text(ctx, name) {
                Some(value) => vec![value],
                None if self.0.ignore_unresolved => Vec::new(),
                None => return Err((VARIABLE_RESOLUTION_FAILED, vec![name.clone()])),
            },
        })
    }

    fn screen(&self, ctx: &MessageContext, message: &Message, check: &Check) -> Inputs {
        for input in self.inputs(ctx, message, &check.target)? {
            if let Some(pattern) = check.patterns.iter().find(|p| p.is_match(&input)) {
                let label = check.target.label().to_string();
                return Err((THREAT_DETECTED, vec![label, pattern.to_string(), input]));
            }
        }
        Ok(Vec::new())
    }
}

#[async_trait]
impl Policy for RegexProtection {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let config = &self.0;
        let found = match source_message(ctx, &config.source) {
            Some(message) => {
                let mut checks = config.checks.iter();
                checks.try_for_each(|check| self.screen(ctx, message, check).map(|_| ()))
            }
            None if variable_text(ctx, &config.source).is_some() => {
                Err((NON_MESSAGE_VARIABLE, vec![config.source.clone()]))
            }
            None => Err((
                SOURCE_NOT_AVAILABLE,
                vec![config.source.clone(), config.name.clone()],
            )),
        };
        found.map_err(|(spec, args)| {
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            spec.fail(ctx, FAMILY, &config.name, &args)
        })
    }
}
