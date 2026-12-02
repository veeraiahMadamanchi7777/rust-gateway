//! The variable that shows a policy's request to answer at once.

/// Reads true once a policy has called `MessageContext::respond_now`
/// (a ResponseCache hit, a CORS preflight answer); the runtime then skips
/// the rest of the request flow and the target, and continues with the
/// response flow. A policy's own code may also set it to true with
/// `ctx.set`; a bundle cannot (`gw_core::is_read_only`).
pub const SKIP_TO_RESPONSE: &str = "gateway.skip_to_response";
