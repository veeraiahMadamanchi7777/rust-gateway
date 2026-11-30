use gw_core::{Message, MessageContext};

/// The message a policy's `<Source>` names: `request`, `response`,
/// `message` (the one for the current flow) or a message a policy
/// created. `None` when there is no such message at this point: a custom
/// name that was never created, or the response during the request flow.
pub fn source_message<'a>(ctx: &'a MessageContext, source: &str) -> Option<&'a Message> {
    match source {
        "message" => Some(ctx.current_message()),
        "request" => Some(&ctx.request),
        "response" if ctx.in_response => Some(&ctx.response),
        "response" => None,
        custom => ctx.messages.get(custom),
    }
}
