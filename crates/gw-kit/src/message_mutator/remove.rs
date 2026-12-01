use super::picks::{headers_to_pairs, pairs_to_headers, remove_nth, Pairs};
use super::selection::{flag, Selection};
use crate::{form, ElementReader};
use gw_core::{ConfigError, Message};

/// A `<Remove>` element. An empty `<Remove/>` clears the whole message.
pub struct RemoveSpec {
    everything: bool,
    headers: Selection,
    query: Selection,
    form: Selection,
    payload: bool,
}

impl RemoveSpec {
    pub fn parse(reader: ElementReader<'_>) -> Result<Self, ConfigError> {
        Ok(RemoveSpec {
            everything: reader.element().children.is_empty(),
            headers: Selection::parse(reader, "Headers", "Header")?,
            query: Selection::parse(reader, "QueryParams", "QueryParam")?,
            form: Selection::parse(reader, "FormParams", "FormParam")?,
            payload: flag(reader, "Payload"),
        })
    }

    pub fn apply(&self, message: &mut Message) {
        if self.everything {
            message.headers.clear();
            message.query.clear();
            message.body.clear();
            return;
        }
        let mut headers = headers_to_pairs(&message.headers);
        strip(&mut headers, &self.headers, true);
        pairs_to_headers(&headers, &mut message.headers);
        strip(&mut message.query, &self.query, false);
        // Form parameters live in a form body only.
        if self.form != Selection::None && form::is_form(message) {
            let mut pairs = form::read(message);
            strip(&mut pairs, &self.form, false);
            form::write(message, &pairs);
        }
        if self.payload {
            message.body.clear();
        }
    }
}

/// Remove the selected names, and the single values picked by index.
fn strip(pairs: &mut Pairs, selection: &Selection, ignore_case: bool) {
    for pick in selection.indexed() {
        remove_nth(pairs, pick, ignore_case);
    }
    pairs.retain(|(n, _)| !selection.includes(n, ignore_case));
}
