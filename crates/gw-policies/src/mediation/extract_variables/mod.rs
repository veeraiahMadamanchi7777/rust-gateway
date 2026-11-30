//! ExtractVariables: copy parts of a message or variable into flow
//! variables, by `{name}` patterns or JSONPath.

mod faults;
mod json;
mod parts;
mod source;

use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::ElementReader;
use json::JsonVariable;
use parts::Extraction;
use source::Source;
use std::sync::Arc;

pub struct ExtractVariables {
    name: String,
    source: Source,
    prefix: Option<String>,
    extractions: Vec<Extraction>,
    json: Vec<JsonVariable>,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    if reader.child("XMLPayload").is_some() {
        return Err(reader.error("XMLPayload", "is not supported by this gateway"));
    }
    let policy = ExtractVariables {
        name: def.name.clone(),
        source: Source::parse(reader),
        prefix: reader.text("VariablePrefix").map(str::to_string),
        extractions: parts::parse_all(reader)?,
        json: json::parse_all(reader)?,
    };
    if policy.extractions.is_empty() && policy.json.is_empty() {
        let problem = "NothingToExtract: the policy has no URIPath, QueryParam, Header, \
                       FormParam, Variable or JSONPayload element";
        return Err(ConfigError::new(&def.name, problem));
    }
    Ok(Arc::new(policy))
}

impl ExtractVariables {
    fn variable(&self, name: &str) -> String {
        match &self.prefix {
            Some(prefix) => format!("{prefix}.{name}"),
            None => name.to_string(),
        }
    }

    fn run(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let needs_message = self.extractions.iter().any(Extraction::reads_message);
        let input = self
            .source
            .read(ctx, needs_message, !self.json.is_empty())
            .map_err(|(fault, arg)| fault.raise(ctx, &self.name, &[&arg]))?;
        for extraction in &self.extractions {
            for (name, value) in extraction.extract(ctx, input.message.as_ref()) {
                ctx.set(&self.variable(&name), value);
            }
        }
        if !self.json.is_empty() {
            let found = json::extract(&self.json, &input.json_text())
                .map_err(|(fault, args)| fault.raise(ctx, &self.name, &[&args.0, &args.1]))?;
            for (name, value) in found {
                ctx.set(&self.variable(&name), value);
            }
        }
        self.source.clear_payload(ctx);
        Ok(())
    }
}

#[async_trait]
impl Policy for ExtractVariables {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        self.run(ctx)
    }
}
