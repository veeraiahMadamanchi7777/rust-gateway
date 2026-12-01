use super::faults::{Failure, JSON_PATH_PARSING_FAILURE, SOURCE_MESSAGE_NOT_AVAILABLE};
use gw_core::{Message, MessageContext, Variables};
use gw_kit::{ElementReader, MessageRef};

/// The `<Source>` element: a message, or a variable holding JSON or XML.
pub struct Source {
    message: MessageRef,
    clear_payload: bool,
}

/// What a policy needs from its source.
#[derive(Clone, Copy)]
pub struct Needs {
    /// A part of a message: path, parameter or header.
    pub message: bool,
    pub json: bool,
}

/// What was read from the source.
pub struct Input {
    pub message: Option<Message>,
    /// True when the message is a response: no path, no query parameters.
    pub is_response: bool,
    /// The source variable's text, when the source is not a message.
    text: Option<String>,
}

/// The media type of a message, lower case, without parameters.
fn media_type(message: &Message) -> String {
    let header = message.headers.get("Content-Type").unwrap_or_default();
    let media = header.split(';').next().unwrap_or_default();
    media.trim().to_ascii_lowercase()
}

fn is_xml(media: &str) -> bool {
    let suffixed = media.starts_with("application/") && media.ends_with("+xml");
    media == "text/xml" || media == "application/xml" || suffixed
}

impl Input {
    /// The payload when the message's Content-Type passes `accepts`; a
    /// source variable has no Content-Type and is always read.
    fn payload(&self, accepts: fn(&str) -> bool) -> Option<String> {
        match &self.message {
            Some(message) => accepts(&media_type(message)).then(|| message.content()),
            None => self.text.clone(),
        }
    }

    /// The JSON to read: only a message with `application/json`.
    pub fn json_text(&self) -> Option<String> {
        self.payload(|media| media == "application/json")
    }

    /// The XML to read: only a message with `text/xml`,
    /// `application/xml` or `application/*+xml`.
    pub fn xml_text(&self) -> Option<String> {
        self.payload(is_xml)
    }

    /// The message when it carries form parameters.
    pub fn form(&self) -> Option<&Message> {
        let form = |m: &&Message| media_type(m) == "application/x-www-form-urlencoded";
        self.message.as_ref().filter(form)
    }
}

impl Source {
    pub fn parse(reader: ElementReader<'_>) -> Self {
        let source = reader.child("Source");
        Source {
            message: MessageRef::parse_or_message(reader.text("Source")),
            clear_payload: source.is_some_and(|s| s.element().bool_attr("clearPayload", false)),
        }
    }

    /// Read the source, failing with the fault Apigee documents when it
    /// cannot be resolved or is not what the policy needs.
    pub fn read(&self, ctx: &MessageContext, needs: Needs) -> Result<Input, Failure> {
        let name = self.message.name();
        let message = self.message.get(ctx).cloned();
        let named = matches!(self.message, MessageRef::Named(_));
        let text = ctx.get(name).filter(|_| named).map(|v| v.to_string());
        if message.is_none() && (needs.message || text.is_none()) {
            let fault = match needs.json && named && text.is_none() {
                true => JSON_PATH_PARSING_FAILURE,
                false => SOURCE_MESSAGE_NOT_AVAILABLE,
            };
            return Err(Failure::new(fault, &[name]));
        }
        let custom_response = named && message.as_ref().is_some_and(|m| m.verb.is_empty());
        Ok(Input {
            is_response: self.message.is_response(ctx) || custom_response,
            message,
            text,
        })
    }

    pub fn clear_payload(&self, ctx: &mut MessageContext) {
        if self.clear_payload {
            if let Some(message) = self.message.get_mut(ctx) {
                message.body.clear();
            }
        }
    }
}
