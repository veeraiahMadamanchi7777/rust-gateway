use super::picks::{headers_to_pairs, nth, pairs_to_headers};
use super::selection::{flag, Selection};
use super::version::{read_version, write_version};
use super::MutateError;
use crate::message::variable_writer::set_pair;
use crate::{form, ElementReader, MessageRef};
use gw_core::{ConfigError, Message, MessageContext, Variables};

/// A `<Copy>` element. An empty `<Copy source="x"/>` copies everything.
pub struct CopySpec {
    source: MessageRef,
    everything: bool,
    headers: Selection,
    query: Selection,
    form: Selection,
    payload: bool,
    path: bool,
    verb: bool,
    status: bool,
    reason: bool,
    version: bool,
}

impl CopySpec {
    pub fn parse(reader: ElementReader<'_>) -> Result<Self, ConfigError> {
        Ok(CopySpec {
            source: MessageRef::parse_or_message(reader.attr("source")),
            everything: reader.element().children.is_empty(),
            headers: Selection::parse(reader, "Headers", "Header")?,
            query: Selection::parse(reader, "QueryParams", "QueryParam")?,
            form: Selection::parse(reader, "FormParams", "FormParam")?,
            payload: flag(reader, "Payload"),
            path: flag(reader, "Path"),
            verb: flag(reader, "Verb"),
            status: flag(reader, "StatusCode"),
            reason: flag(reader, "ReasonPhrase"),
            version: flag(reader, "Version"),
        })
    }

    /// A source that cannot be resolved has no effect; one that is set but
    /// is not a message is VariableOfNonMsgType.
    pub fn apply(
        &self,
        ctx: &mut MessageContext,
        target: &MessageRef,
        response: bool,
    ) -> Result<(), MutateError> {
        let name = self.source.name().to_string();
        let source = match self.source.get(ctx) {
            Some(message) => message.clone(),
            None if ctx.get(&name).is_some() => return Err(MutateError::NotAMessage(name)),
            None => return Ok(()),
        };
        if self.version && !response {
            if let Some(version) = read_version(ctx, &self.source) {
                write_version(ctx, target, &version);
            }
        }
        let to = super::message(ctx, target)?;
        if self.everything {
            *to = source;
            return Ok(());
        }
        self.copy_headers(&source, to);
        self.copy_params(&source, to, response);
        self.copy_flagged(&source, to, response);
        Ok(())
    }

    fn copy_headers(&self, from: &Message, to: &mut Message) {
        let mut seen: Vec<&str> = Vec::new();
        for (name, _) in from.headers.iter() {
            let first = !seen.iter().any(|s| s.eq_ignore_ascii_case(name));
            if first && self.headers.includes(name, true) {
                seen.push(name);
                to.headers.remove(name);
                for value in from.headers.get_all(name) {
                    to.headers.add(name, value);
                }
            }
        }
        let pairs = headers_to_pairs(&from.headers);
        let mut target = headers_to_pairs(&to.headers);
        for pick in self.headers.indexed() {
            if let Some(value) = nth(&pairs, pick, true) {
                target.retain(|(n, _)| !n.eq_ignore_ascii_case(&pick.name));
                target.push((pick.name.clone(), value));
            }
        }
        pairs_to_headers(&target, &mut to.headers);
    }

    /// Query and form parameters belong to requests; form parameters are
    /// copied from a form only.
    fn copy_params(&self, from: &Message, to: &mut Message, response: bool) {
        if response {
            return;
        }
        copy_pairs(&from.query, &mut to.query, &self.query);
        if self.form != Selection::None && form::is_form(from) {
            let mut pairs = form::read(to);
            copy_pairs(&form::read(from), &mut pairs, &self.form);
            form::write(to, &pairs);
        }
    }

    /// Path and verb go to a request, status and reason to a response, and
    /// only when the source has them.
    fn copy_flagged(&self, from: &Message, to: &mut Message, response: bool) {
        if self.payload {
            to.body = from.body.clone();
        }
        if self.path && !response && !from.path.is_empty() {
            to.path = from.path.clone();
        }
        if self.verb && !response && !from.verb.is_empty() {
            to.verb = from.verb.clone();
        }
        if self.status && response && from.status != 0 {
            to.status = from.status;
        }
        if self.reason && response && !from.reason.is_empty() {
            to.reason = from.reason.clone();
        }
    }
}

fn copy_pairs(from: &[(String, String)], to: &mut Vec<(String, String)>, selection: &Selection) {
    for (name, value) in from {
        if selection.includes(name, false) {
            set_pair(to, name, value);
        }
    }
    for pick in selection.indexed() {
        if let Some(value) = nth(from, pick, false) {
            set_pair(to, &pick.name, &value);
        }
    }
}
