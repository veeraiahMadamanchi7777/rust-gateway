use gw_core::{Message, MessageContext};

/// Names a message in the context: `request`, `response`, `message` (the
/// one the current flow works on) or a custom message created by a policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageRef {
    Request,
    Response,
    Message,
    Named(String),
}

impl MessageRef {
    pub fn parse(name: &str) -> Self {
        match name.trim() {
            "request" => MessageRef::Request,
            "response" => MessageRef::Response,
            "message" | "" => MessageRef::Message,
            other => MessageRef::Named(other.to_string()),
        }
    }

    /// A name taken exactly as written: no trimming, and an empty name is
    /// a custom message called `""`. The threat protection policies'
    /// `<Source>`.
    pub fn parse_exact(name: &str) -> Self {
        match name {
            "request" => MessageRef::Request,
            "response" => MessageRef::Response,
            "message" => MessageRef::Message,
            other => MessageRef::Named(other.to_string()),
        }
    }

    /// An optional configured name; absent means `message`.
    pub fn parse_or_message(name: Option<&str>) -> Self {
        name.map_or(MessageRef::Message, MessageRef::parse)
    }

    pub fn name(&self) -> &str {
        match self {
            MessageRef::Request => "request",
            MessageRef::Response => "response",
            MessageRef::Message => "message",
            MessageRef::Named(name) => name,
        }
    }

    /// True when this names the response at this point of the flow.
    pub fn is_response(&self, ctx: &MessageContext) -> bool {
        match self {
            MessageRef::Response => true,
            MessageRef::Message => ctx.in_response,
            _ => false,
        }
    }

    /// The message for reading. The response does not exist before the
    /// response flow starts (unless a policy wrote it), and a custom
    /// message not before it is created.
    pub fn get<'a>(&self, ctx: &'a MessageContext) -> Option<&'a Message> {
        self.read(ctx, ResponseFrom::FirstWrite)
    }

    /// As [`get`](Self::get), with the rule for when the response exists.
    pub fn read<'a>(&self, ctx: &'a MessageContext, from: ResponseFrom) -> Option<&'a Message> {
        let response = match from {
            ResponseFrom::FirstWrite => response_exists(ctx),
            ResponseFrom::ResponseFlow => ctx.in_response,
        };
        match self {
            MessageRef::Request => Some(&ctx.request),
            MessageRef::Response => response.then_some(&ctx.response),
            MessageRef::Message => Some(ctx.current_message()),
            MessageRef::Named(name) => ctx.messages.get(name),
        }
    }

    pub fn get_mut<'a>(&self, ctx: &'a mut MessageContext) -> Option<&'a mut Message> {
        match self {
            MessageRef::Request => Some(&mut ctx.request),
            MessageRef::Response if response_exists(ctx) => Some(&mut ctx.response),
            MessageRef::Response => None,
            MessageRef::Message if ctx.in_response => Some(&mut ctx.response),
            MessageRef::Message => Some(&mut ctx.request),
            MessageRef::Named(name) => ctx.messages.get_mut(name),
        }
    }

    /// Create or replace the message.
    pub fn put(&self, ctx: &mut MessageContext, message: Message) {
        match self {
            MessageRef::Request => ctx.request = message,
            MessageRef::Response => ctx.response = message,
            MessageRef::Message if ctx.in_response => ctx.response = message,
            MessageRef::Message => ctx.request = message,
            MessageRef::Named(name) => {
                ctx.messages.insert(name.clone(), message);
            }
        }
    }
}

/// When `response` can be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseFrom {
    /// From the response flow, or earlier once a policy has written it.
    FirstWrite,
    /// Only in the response flow (the threat protection policies).
    ResponseFlow,
}

fn response_exists(ctx: &MessageContext) -> bool {
    ctx.in_response || ctx.response != Message::default()
}
