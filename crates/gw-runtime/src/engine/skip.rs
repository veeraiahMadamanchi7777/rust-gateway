//! A policy has put a complete response in the context
//! (`MessageContext::respond_now`), so the rest of the request path is
//! skipped.

use gw_core::MessageContext;

/// True while the request path should be skipped: a policy has responded
/// and the response flows have not started yet.
pub fn skipping(ctx: &MessageContext) -> bool {
    !ctx.in_response && ctx.responding_now()
}
