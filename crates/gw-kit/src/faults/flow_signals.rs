//! Flow variables through which policies ask the runtime for something.

/// Set to true by a policy that has put a complete response in
/// `ctx.response` (a ResponseCache hit, a CORS preflight answer). The
/// runtime then skips the rest of the request flow and the target, and
/// continues with the response flow.
pub const SKIP_TO_RESPONSE: &str = "gateway.skip_to_response";
