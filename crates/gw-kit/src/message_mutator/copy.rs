use super::selection::{flag, Selection};
use super::MutateError;
use crate::variable_writer::set_pair;
use crate::{form, ElementReader, MessageRef};
use gw_core::{Message, MessageContext, Variables};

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
}

impl CopySpec {
    pub fn parse(reader: ElementReader<'_>) -> Self {
        CopySpec {
            source: MessageRef::parse_or_message(reader.attr("source")),
            everything: reader.element().children.is_empty(),
            headers: Selection::parse(reader, "Headers", "Header"),
            query: Selection::parse(reader, "QueryParams", "QueryParam"),
            form: Selection::parse(reader, "FormParams", "FormParam"),
            payload: flag(reader, "Payload"),
            path: flag(reader, "Path"),
            verb: flag(reader, "Verb"),
            status: flag(reader, "StatusCode"),
            reason: flag(reader, "ReasonPhrase"),
        }
    }

    pub fn apply(&self, ctx: &mut MessageContext, target: &MessageRef) -> Result<(), MutateError> {
        let name = self.source.name().to_string();
        let source = match self.source.get(ctx) {
            Some(message) => message.clone(),
            None if ctx.get(&name).is_some() => return Err(MutateError::NotAMessage(name)),
            None => return Err(MutateError::UnresolvedVariable(name)),
        };
        let to = super::message(ctx, target)?;
        if self.everything {
            *to = source;
            return Ok(());
        }
        self.copy_named(&source, to);
        self.copy_flagged(&source, to);
        Ok(())
    }

    fn copy_named(&self, from: &Message, to: &mut Message) {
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
        for (name, value) in &from.query {
            if self.query.includes(name, false) {
                set_pair(&mut to.query, name, value);
            }
        }
        if self.form != Selection::None {
            let mut pairs = form::read(to);
            for (name, value) in form::read(from) {
                if self.form.includes(&name, false) {
                    set_pair(&mut pairs, &name, &value);
                }
            }
            form::write(to, &pairs);
        }
    }

    fn copy_flagged(&self, from: &Message, to: &mut Message) {
        if self.payload {
            to.body = from.body.clone();
        }
        if self.path {
            to.path = from.path.clone();
        }
        if self.verb {
            to.verb = from.verb.clone();
        }
        if self.status {
            to.status = from.status;
        }
        if self.reason {
            to.reason = from.reason.clone();
        }
    }
}
