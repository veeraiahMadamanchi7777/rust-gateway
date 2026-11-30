use super::faults::{JSON_PATH_PARSING_FAILURE, SOURCE_MESSAGE_NOT_AVAILABLE};
use gw_core::{Message, MessageContext, Variables};
use gw_kit::{ElementReader, FaultDef, MessageRef};

/// The `<Source>` element: a message, or for JSON a variable holding text.
pub struct Source {
    message: MessageRef,
    clear_payload: bool,
}

/// What was read from the source.
pub struct Input {
    pub message: Option<Message>,
    /// The source variable's text, when the source is not a message.
    text: Option<String>,
}

impl Input {
    pub fn json_text(&self) -> String {
        match (&self.message, &self.text) {
            (Some(message), _) => message.content(),
            (None, text) => text.clone().unwrap_or_default(),
        }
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

    /// Read the source, failing with the fault Apigee documents when a
    /// part of the policy needs something that is not there.
    pub fn read(
        &self,
        ctx: &MessageContext,
        needs_message: bool,
        needs_json: bool,
    ) -> Result<Input, (FaultDef, String)> {
        let name = self.message.name().to_string();
        let message = self.message.get(ctx).cloned();
        let named = matches!(self.message, MessageRef::Named(_));
        let text = ctx.get(&name).filter(|_| named).map(|v| v.to_string());
        if message.is_none() {
            if named && needs_json && text.is_none() {
                return Err((JSON_PATH_PARSING_FAILURE, name));
            }
            if needs_message || !named {
                return Err((SOURCE_MESSAGE_NOT_AVAILABLE, name));
            }
        }
        Ok(Input { message, text })
    }

    pub fn clear_payload(&self, ctx: &mut MessageContext) {
        if self.clear_payload {
            if let Some(message) = self.message.get_mut(ctx) {
                message.body.clear();
            }
        }
    }
}
