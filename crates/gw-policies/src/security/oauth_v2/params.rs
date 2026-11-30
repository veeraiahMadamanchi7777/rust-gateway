//! Request parameters of the OAuth endpoints. A parameter comes from the
//! variable its element names, or from its default location.

use gw_core::{MessageContext, Variables};
use gw_kit::{form, form_param};

fn present(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// A query parameter, percent-decoded.
fn query_param(ctx: &MessageContext, name: &str) -> Option<String> {
    let raw = ctx.request.query_param(name)?;
    let decoded = form::decode(&format!("v={raw}")).into_iter().next();
    decoded.map(|(_, value)| value)
}

/// The value of a flow variable named in the policy. Query and form
/// parameters are read decoded.
pub fn variable(ctx: &MessageContext, name: &str) -> Option<String> {
    let found = if let Some(param) = name.strip_prefix("request.queryparam.") {
        query_param(ctx, param)
    } else if let Some(param) = name.strip_prefix("request.formparam.") {
        form_param(&ctx.request, param)
    } else {
        ctx.get(name).map(|v| v.to_string())
    };
    present(found)
}

/// A token endpoint parameter: its configured variable, else the form body.
pub fn parameter(ctx: &MessageContext, location: &Option<String>, name: &str) -> Option<String> {
    match location {
        Some(name) => variable(ctx, name),
        None => present(form_param(&ctx.request, name)),
    }
}

/// An authorization endpoint parameter: its configured variable, else
/// the query string, else the form body.
pub fn front_parameter(
    ctx: &MessageContext,
    location: &Option<String>,
    name: &str,
) -> Option<String> {
    match location {
        Some(name) => variable(ctx, name),
        None => present(query_param(ctx, name)).or_else(|| parameter(ctx, &None, name)),
    }
}
