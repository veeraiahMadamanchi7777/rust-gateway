//! ExtractVariables: copy parts of a message or variable into flow
//! variables, by `{name}` patterns, JSONPath or XPath.

mod deploy_error;
mod faults;
mod json;
mod part_value;
mod parts;
mod pattern_check;
mod source;
mod var_type;
mod writer;
mod xml;

use async_trait::async_trait;
use faults::Failure;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Value};
use gw_kit::ElementReader;
use json::JsonVariable;
use parts::Extraction;
use source::{Needs, Source};
use std::sync::Arc;
use writer::Writer;
use xml::XmlPayload;

pub struct ExtractVariables {
    name: String,
    source: Source,
    prefix: Option<String>,
    ignore_unresolved: bool,
    extractions: Vec<Extraction>,
    json: Vec<JsonVariable>,
    xml: Option<XmlPayload>,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let policy = ExtractVariables {
        name: def.name.clone(),
        source: Source::parse(reader),
        prefix: reader.text("VariablePrefix").map(str::to_string),
        ignore_unresolved: reader.bool("IgnoreUnresolvedVariables", false)?,
        extractions: parts::parse_all(reader, &def.name)?,
        json: json::parse_all(reader, &def.name)?,
        xml: xml::parse(reader, &def.name)?,
    };
    if policy.extractions.is_empty() && policy.json.is_empty() && policy.xml.is_none() {
        let problem = "the policy has no URIPath, QueryParam, Header, FormParam, Variable, \
                       JSONPayload or XMLPayload element";
        return Err(deploy_error::deploy_error(
            &def.name,
            "NothingToExtract",
            problem,
        ));
    }
    Ok(Arc::new(policy))
}

impl ExtractVariables {
    fn run(&self, ctx: &mut MessageContext) -> Result<(), Failure> {
        let needs = Needs {
            message: self.extractions.iter().any(Extraction::reads_message),
            json: !self.json.is_empty(),
        };
        let input = self.source.read(ctx, needs)?;
        let ignore = self.ignore_unresolved;
        let mut writer = Writer::new(self.prefix.as_deref());
        for extraction in &self.extractions {
            for (name, value) in extraction.extract(ctx, &input, ignore)? {
                writer.set(ctx, &name, Value::Str(value))?;
            }
        }
        let mut found = Vec::new();
        if let Some(text) = input.json_text().filter(|_| !self.json.is_empty()) {
            found.extend(json::extract(&self.json, &text, ctx, ignore)?);
        }
        if let (Some(xml), Some(text)) = (&self.xml, input.xml_text()) {
            found.extend(xml.extract(&text)?);
        }
        for (name, value) in found {
            writer.set(ctx, &name, value)?;
        }
        self.source.clear_payload(ctx);
        Ok(())
    }
}

#[async_trait]
impl Policy for ExtractVariables {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        self.run(ctx)
            .map_err(|failure| failure.raise(ctx, &self.name))
    }
}
