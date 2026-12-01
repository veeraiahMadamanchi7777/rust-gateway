//! The CORS response headers of an actual (non-preflight) request. The
//! CORS policy records its decision in `cross_origin_resource_sharing.*`
//! during the request flow; these headers are then added to whatever
//! response goes out, error responses included. The CORS policy and the
//! runtime both call this.

use crate::variable_text;
use gw_core::MessageContext;

/// The variable prefix the CORS policy writes its decision under.
pub const CORS_VARS: &str = "cross_origin_resource_sharing";

/// Add the CORS headers decided in the request flow to `ctx.response`.
/// Does nothing when no CORS policy allowed an origin.
pub fn apply_cors_response_headers(ctx: &mut MessageContext) {
    let var = |name: &str| variable_text(ctx, &format!("{CORS_VARS}.{name}"));
    let Some(origin) = var("allow.origin") else {
        return;
    };
    let headers = [
        ("Access-Control-Allow-Origin", Some(origin)),
        ("Access-Control-Allow-Credentials", var("allow.credentials")),
        ("Access-Control-Expose-Headers", var("expose.headers")),
    ];
    for (name, value) in headers {
        if let Some(value) = value {
            ctx.response.headers.set(name, &value);
        }
    }
}
