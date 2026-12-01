use gw_core::{Message, MessageContext, Variables};
use gw_kit::{ElementReader, MessageRef, MutateError};

/// The `<AssignTo>` element: which message the policy works on and whether
/// it is created first.
pub struct Target {
    message: MessageRef,
    create_new: Option<bool>,
    /// `type`: true for a response, false for a request, `None` to follow
    /// the flow the policy runs in.
    response: Option<bool>,
}

impl Target {
    pub fn parse(reader: ElementReader<'_>) -> Self {
        let assign_to = reader.child("AssignTo");
        let attr = |name: &str| assign_to.and_then(|a| a.attr(name));
        Target {
            message: MessageRef::parse(assign_to.map_or("", |a| a.element().text.as_str())),
            create_new: attr("createNew").map(|v| v.eq_ignore_ascii_case("true")),
            response: attr("type").map(|v| v.eq_ignore_ascii_case("response")),
        }
    }

    /// The message to act on, created when the configuration asks for it.
    pub fn resolve(&self, ctx: &mut MessageContext) -> Result<MessageRef, MutateError> {
        let exists = self.message.get(ctx).is_some();
        let name = self.message.name();
        match self.create_new {
            Some(true) => self.message.put(ctx, self.new_message(ctx)),
            None if !exists => self.message.put(ctx, self.new_message(ctx)),
            Some(false) if !exists && ctx.get(name).is_some() => {
                return Err(MutateError::NotAMessage(name.to_string()))
            }
            Some(false) if !exists => {
                return Err(MutateError::UnresolvedVariable(name.to_string()))
            }
            _ => {}
        }
        Ok(self.message.clone())
    }

    fn new_message(&self, ctx: &MessageContext) -> Message {
        // Without `type`, a new message follows the flow the policy runs in.
        let by_flow = match &self.message {
            MessageRef::Named(_) => ctx.in_response,
            other => other.is_response(ctx),
        };
        let response = self.response.unwrap_or(by_flow);
        if response {
            let mut message = Message::response(200);
            message.reason = "OK".into();
            message
        } else {
            Message::request("GET", "/")
        }
    }
}
