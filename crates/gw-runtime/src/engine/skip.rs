//! `gw_core::SKIP_TO_RESPONSE`: a policy has put a complete response in the
//! context, so the rest of the request path is skipped.

use gw_core::SKIP_TO_RESPONSE;
use gw_core::{MessageContext, Variables};

/// True while the request path should be skipped: the signal is set and
/// the response flows have not started yet.
pub fn skipping(ctx: &MessageContext) -> bool {
    if ctx.in_response {
        return false;
    }
    let signal = ctx.get(SKIP_TO_RESPONSE).map(|v| v.to_string());
    signal.is_some_and(|text| text.eq_ignore_ascii_case("true"))
}
