//! XMLThreatProtection: rejects XML payloads that exceed limits on the
//! length of names and values and on the structure of the document.
//!
//! The reference page gives the fault codes, the status and the shape of
//! the `ExecutionFailed` fault string; the wording of each reason is this
//! gateway's.

mod depth_guard;
mod element;
mod limits;
mod scan;
mod screen;
mod start_tag;

use async_trait::async_trait;
use gw_core::{ConfigError, Fault, Message, MessageContext, Policy, PolicyDef, Variables};
use gw_kit::{ElementReader, FaultSpec, MessageRef};
use limits::Limits;
use std::sync::Arc;

gw_kit::fault_catalog! { "steps.xmlthreatprotection", failed = "xmlattack" =>
    EXECUTION_FAILED: ExecutionFailed, 500, "XMLThreatProtection[{policy}]: Execution failed. reason: XMLThreatProtection[{policy}]: {0}";
    INVALID_XML_PAYLOAD: InvalidXMLPayload, 500, "XMLThreatProtection[{policy}]: Execution failed. reason: XMLThreatProtection[{policy}]: {0}";
    SOURCE_UNAVAILABLE: SourceUnavailable, 500, "XMLThreatProtection[{policy}]: Source {0} is not available";
    NON_MESSAGE_VARIABLE: NonMessageVariable, 500, "XMLThreatProtection[{policy}]: Variable {0} does not resolve to a Message";
}

struct XmlThreatProtection {
    name: String,
    source: String,
    limits: Limits,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    Ok(Arc::new(XmlThreatProtection {
        name: def.name.clone(),
        source: reader.text("Source").unwrap_or("request").to_string(),
        limits: limits::read(&reader)?,
    }))
}

/// The policy runs only for `application/xml`; parameters such as a
/// charset are not part of the media type.
fn is_xml(message: &Message) -> bool {
    let content_type = message.headers.get("Content-Type").unwrap_or_default();
    let media_type = content_type.split(';').next().unwrap_or_default();
    media_type.trim().eq_ignore_ascii_case("application/xml")
}

impl XmlThreatProtection {
    /// `<Source>` is one of `request`, `response` and `message`; any
    /// other name is not a source, whatever it holds.
    fn message<'a>(&self, ctx: &'a MessageContext) -> Result<&'a Message, FaultSpec> {
        match self.source.as_str() {
            "request" | "response" | "message" => MessageRef::parse(&self.source)
                .get(ctx)
                .ok_or(SOURCE_UNAVAILABLE),
            other if ctx.messages.contains_key(other) => Err(SOURCE_UNAVAILABLE),
            other if ctx.get(other).is_some() => Err(NON_MESSAGE_VARIABLE),
            _ => Err(SOURCE_UNAVAILABLE),
        }
    }
}

#[async_trait]
impl Policy for XmlThreatProtection {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let outcome = match self.message(ctx) {
            Ok(message) if is_xml(message) => screen::screen(&message.body, &self.limits),
            Ok(_) => Ok(()),
            Err(spec) => Err(spec.with(&[&self.source])),
        };
        outcome.map_err(|refusal| refusal.raise(ctx, &self.name))
    }
}
