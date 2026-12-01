use super::fields::{Fields, Rendered};
use super::payload::Payload;
use super::MutateError;
use crate::{render_checked, ElementReader};
use gw_core::{ConfigError, Message, Variables};
use gw_expr::Template;

/// A `<Set>` element.
pub struct SetSpec {
    fields: Fields,
    payload: Option<Payload>,
    path: Option<Template>,
    verb: Option<Template>,
    version: Option<Template>,
    status: Option<Template>,
    reason: Option<Template>,
}

/// A `<Set>` with every template rendered, ready to write.
pub struct RenderedSet<'a> {
    fields: Rendered,
    payload: Option<(&'a Payload, String)>,
    path: Option<String>,
    verb: Option<String>,
    /// Written by the mutator, which knows the target's name.
    pub version: Option<String>,
    status: Option<String>,
    reason: Option<String>,
}

impl SetSpec {
    pub fn parse(reader: ElementReader<'_>) -> Result<Self, ConfigError> {
        Ok(SetSpec {
            fields: Fields::parse(reader)?,
            payload: Payload::parse(reader)?,
            path: reader.template("Path")?,
            verb: reader.template("Verb")?,
            version: reader.template("Version")?,
            status: reader.template("StatusCode")?,
            reason: reader.template("ReasonPhrase")?,
        })
    }

    pub fn render(
        &self,
        vars: &dyn Variables,
        lenient: bool,
    ) -> Result<RenderedSet<'_>, MutateError> {
        let text = |template: &Option<Template>| -> Result<Option<String>, MutateError> {
            template
                .as_ref()
                .map(|t| render_checked(t, vars, lenient))
                .transpose()
                .map_err(MutateError::UnresolvedVariable)
        };
        let payload = match &self.payload {
            Some(payload) => Some((payload, payload.render(vars, lenient)?)),
            None => None,
        };
        Ok(RenderedSet {
            fields: self.fields.render(vars, lenient)?,
            payload,
            path: text(&self.path)?,
            verb: text(&self.verb)?,
            version: text(&self.version)?,
            status: text(&self.status)?,
            reason: text(&self.reason)?,
        })
    }
}

impl RenderedSet<'_> {
    /// Path and verb are set on a request only, status and reason phrase
    /// on a response only; elsewhere they have no effect.
    pub fn set_on(self, message: &mut Message, response: bool) {
        self.fields.set_on(message, response);
        if let Some((payload, text)) = self.payload {
            payload.write(text, message);
        }
        if response {
            if let Some(code) = self.status.and_then(|s| s.trim().parse().ok()) {
                message.status = code;
            }
            if let Some(reason) = self.reason {
                message.reason = reason;
            }
            return;
        }
        if let Some(path) = self.path {
            message.path = path;
        }
        if let Some(verb) = self.verb {
            message.verb = verb;
        }
    }
}
