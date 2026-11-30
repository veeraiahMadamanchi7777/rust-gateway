use super::selection::{flag, Selection};
use crate::{form, ElementReader};
use gw_core::Message;

/// A `<Remove>` element. An empty `<Remove/>` clears the whole message.
pub struct RemoveSpec {
    everything: bool,
    headers: Selection,
    query: Selection,
    form: Selection,
    payload: bool,
}

impl RemoveSpec {
    pub fn parse(reader: ElementReader<'_>) -> Self {
        RemoveSpec {
            everything: reader.element().children.is_empty(),
            headers: Selection::parse(reader, "Headers", "Header"),
            query: Selection::parse(reader, "QueryParams", "QueryParam"),
            form: Selection::parse(reader, "FormParams", "FormParam"),
            payload: flag(reader, "Payload"),
        }
    }

    pub fn apply(&self, message: &mut Message) {
        if self.everything {
            message.headers.clear();
            message.query.clear();
            message.body.clear();
            return;
        }
        let doomed: Vec<String> = message
            .headers
            .iter()
            .filter(|(name, _)| self.headers.includes(name, true))
            .map(|(name, _)| name.to_string())
            .collect();
        for name in doomed {
            message.headers.remove(&name);
        }
        message
            .query
            .retain(|(n, _)| !self.query.includes(n, false));
        if self.form != Selection::None {
            let mut pairs = form::read(message);
            pairs.retain(|(n, _)| !self.form.includes(n, false));
            form::write(message, &pairs);
        }
        if self.payload {
            message.body.clear();
        }
    }
}
