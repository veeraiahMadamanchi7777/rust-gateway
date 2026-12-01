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
use gw_kit::{ElementReader, FaultSpec, MessageRef, ResponseFrom};
use limits::Limits;
use std::sync::Arc;

gw_kit::fault_catalog! { "steps.xmlthreatprotection" =>
    EXECUTION_FAILED: ExecutionFailed, 500, "XMLThreatProtection[{0}]: Execution failed. reason: XMLThreatProtection[{0}]: {1}";
    INVALID_XML_PAYLOAD: InvalidXMLPayload, 500, "XMLThreatProtection[{0}]: Execution failed. reason: XMLThreatProtection[{0}]: {1}";
    SOURCE_UNAVAILABLE: SourceUnavailable, 500, "XMLThreatProtection[{0}]: Source {1} is not available";
    NON_MESSAGE_VARIABLE: NonMessageVariable, 500, "XMLThreatProtection[{0}]: Variable {1} does not resolve to a Message";
}

/// Prefix of the `xmlattack.<policy>.failed` variable.
const FAMILY: &str = "xmlattack";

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
            "request" | "response" | "message" => MessageRef::parse_exact(&self.source)
                .read(ctx, ResponseFrom::ResponseFlow)
                .ok_or(SOURCE_UNAVAILABLE),
            other if ctx.messages.contains_key(other) => Err(SOURCE_UNAVAILABLE),
            other if ctx.get(other).is_some() => Err(NON_MESSAGE_VARIABLE),
            _ => Err(SOURCE_UNAVAILABLE),
        }
    }

    fn fail(&self, ctx: &mut MessageContext, spec: FaultSpec, detail: &str) -> Fault {
        spec.fail(ctx, FAMILY, &self.name, &[&self.name, detail])
    }
}

#[async_trait]
impl Policy for XmlThreatProtection {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let outcome = match self.message(ctx) {
            Ok(message) if is_xml(message) => screen::screen(&message.body, &self.limits),
            Ok(_) => Ok(()),
            Err(spec) => Err((spec, self.source.clone())),
        };
        outcome.map_err(|(spec, detail)| self.fail(ctx, spec, &detail))
    }
}
