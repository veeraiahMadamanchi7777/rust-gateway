use super::MutateError;
use crate::{inner_content, render_checked, ElementReader};
use gw_core::{ConfigError, Message, Variables};
use gw_expr::Template;

/// A `<Payload>`: a message template, optionally with a content type and
/// with custom variable delimiters (the older `variablePrefix` syntax).
pub struct Payload {
    content_type: Option<String>,
    body: Body,
}

enum Body {
    Template(Template),
    Delimited {
        text: String,
        prefix: String,
        suffix: String,
    },
}

impl Payload {
    pub fn parse(reader: ElementReader<'_>) -> Result<Option<Self>, ConfigError> {
        let Some(payload) = reader.child("Payload") else {
            return Ok(None);
        };
        let text = inner_content(payload.element());
        let body =
            match (
                payload.attr("variablePrefix"),
                payload.attr("variableSuffix"),
            ) {
                (Some(prefix), Some(suffix)) if !prefix.is_empty() && !suffix.is_empty() => {
                    Body::Delimited {
                        text,
                        prefix: prefix.to_string(),
                        suffix: suffix.to_string(),
                    }
                }
                _ => Body::Template(Template::parse(&text).map_err(|e| {
                    reader.error("Payload", &format!("InvalidPayload: {}", e.message))
                })?),
            };
        Ok(Some(Payload {
            content_type: payload.attr("contentType").map(str::to_string),
            body,
        }))
    }

    pub fn render(&self, vars: &dyn Variables, lenient: bool) -> Result<String, MutateError> {
        match &self.body {
            Body::Template(template) => render_checked(template, vars, lenient),
            Body::Delimited {
                text,
                prefix,
                suffix,
            } => delimited(text, prefix, suffix, vars, lenient),
        }
        .map_err(MutateError::UnresolvedVariable)
    }

    pub fn write(&self, text: String, message: &mut Message) {
        message.body = text.into_bytes();
        if let Some(content_type) = &self.content_type {
            message.headers.set("Content-Type", content_type);
        }
    }
}

/// Replace `<prefix>name<suffix>` with the variable's value.
fn delimited(
    text: &str,
    prefix: &str,
    suffix: &str,
    vars: &dyn Variables,
    lenient: bool,
) -> Result<String, String> {
    let (mut out, mut rest) = (String::new(), text);
    while let Some(start) = rest.find(prefix) {
        let after = &rest[start + prefix.len()..];
        let Some(end) = after.find(suffix) else { break };
        out.push_str(&rest[..start]);
        let name = &after[..end];
        match vars.get(name).filter(|v| !v.is_null()) {
            Some(value) => out.push_str(&value.to_string()),
            None if lenient => {}
            None => return Err(name.to_string()),
        }
        rest = &after[end + suffix.len()..];
    }
    out.push_str(rest);
    Ok(out)
}
