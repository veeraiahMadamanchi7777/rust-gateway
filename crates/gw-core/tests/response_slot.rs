//! The response exists once the target answered or a policy wrote one,
//! even when what was written equals an empty message (R5.9).
use gw_core::{Message, MessageContext};

#[test]
fn there_is_no_response_before_one_is_written() {
    let ctx = MessageContext::new(Message::default());
    assert!(!ctx.has_response());
    assert_eq!(ctx.response(), &Message::default());
}

#[test]
fn an_empty_response_written_by_a_policy_exists() {
    let mut ctx = MessageContext::new(Message::default());
    ctx.set_response(Message::default());
    assert!(ctx.has_response());
    assert_eq!(ctx.take_response(), Some(Message::default()));
    assert!(!ctx.has_response());
}
