use super::faults::{Failure, EXECUTION_FAILED};
use super::source::Input;
use gw_core::{Message, MessageContext, Variables};
use gw_kit::form;

/// Where a pattern group reads its input from.
pub enum Part {
    UriPath,
    /// A named value and its 1-based occurrence (`w.2` is the second `w`).
    Query(String, usize),
    Header(String, usize),
    /// `name.values`: every header of that name.
    HeaderValues(String),
    Form(String, usize),
    Variable(String),
}

/// Split `w.2` into the name and its occurrence.
fn indexed(name: &str) -> (String, usize) {
    match name.rsplit_once('.') {
        Some((base, index)) if index.parse::<usize>().is_ok_and(|i| i > 0) => {
            (base.to_string(), index.parse().unwrap_or(1))
        }
        _ => (name.to_string(), 1),
    }
}

fn nth(pairs: &[(String, String)], name: &str, n: usize) -> Option<String> {
    let mut named = pairs.iter().filter(|(k, _)| k == name);
    named.nth(n - 1).map(|(_, v)| v.clone())
}

/// A query parameter value as the client meant it: the listener keeps
/// it percent-encoded.
fn decoded(value: String) -> String {
    let pairs = form::decode(&format!("v={value}"));
    pairs.into_iter().next().map_or(value, |(_, v)| v)
}

impl Part {
    pub fn parse(element: &str, name: &str) -> Part {
        let (base, n) = indexed(name);
        match (element, name.strip_suffix(".values")) {
            ("URIPath", _) => Part::UriPath,
            ("QueryParam", _) => Part::Query(base, n),
            ("Header", Some(all)) => Part::HeaderValues(all.to_string()),
            ("Header", None) => Part::Header(base, n),
            ("FormParam", _) => Part::Form(base, n),
            _ => Part::Variable(name.to_string()),
        }
    }

    /// The text the patterns are applied to; `None` when the message has
    /// no such part. A `<Variable>` that does not resolve is an error
    /// unless unresolved variables are ignored.
    pub fn value(
        &self,
        ctx: &MessageContext,
        input: &Input,
        ignore_unresolved: bool,
    ) -> Result<Option<String>, Failure> {
        let Part::Variable(name) = self else {
            return Ok(self.message_part(ctx, input));
        };
        let value = ctx.get(name).filter(|v| !v.is_null());
        if value.is_none() && !ignore_unresolved {
            let reason = format!("the variable {name} is not resolved");
            return Err(Failure::new(EXECUTION_FAILED, &[&reason]));
        }
        Ok(value.map(|v| v.to_string()))
    }

    fn message_part(&self, ctx: &MessageContext, input: &Input) -> Option<String> {
        let message: &Message = input.message.as_ref()?;
        let request = (!input.is_response).then_some(message);
        match self {
            Part::UriPath => {
                let suffix = ctx.get("proxy.pathsuffix").map(|v| v.to_string());
                suffix
                    .or_else(|| Some(request?.path.clone()))
                    .filter(|_| request.is_some())
            }
            Part::Query(name, n) => nth(&request?.query, name, *n).map(decoded),
            Part::Form(name, n) => nth(&form::read(input.form()?), name, *n),
            Part::Header(name, n) => {
                let values = message.headers.get_all(name);
                values.get(n - 1).map(|v| v.to_string())
            }
            Part::HeaderValues(name) => {
                let values = message.headers.get_all(name);
                (!values.is_empty()).then(|| values.join(","))
            }
            Part::Variable(_) => None,
        }
    }
}
