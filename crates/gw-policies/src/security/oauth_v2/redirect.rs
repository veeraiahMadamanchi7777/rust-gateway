//! Redirect URIs of the authorization code and implicit grants: which
//! URI the answer goes to, and the 302 that sends it there.

use super::faults::{invalid, Refusal};
use gw_core::{Message, MessageContext};
use gw_kit::form;

/// Where to redirect, and whether the request named the URI itself.
/// A registered callback URL has to be a prefix of a requested URI;
/// without one any requested URI is taken.
pub fn target(callback: &str, requested: Option<String>) -> Result<(String, bool), Refusal> {
    match (callback.is_empty(), requested) {
        (true, None) => Err(invalid("Redirection URI is required")),
        (false, None) => Ok((callback.to_string(), false)),
        (false, Some(uri)) if !uri.starts_with(callback) => {
            Err(invalid(format!("Invalid redirection uri {uri}")))
        }
        (_, Some(uri)) => Ok((uri, true)),
    }
}

fn encoded(pairs: &[(&str, String)]) -> String {
    let owned: Vec<(String, String)> = pairs
        .iter()
        .map(|(n, v)| (n.to_string(), v.clone()))
        .collect();
    form::encode(&owned)
}

/// `uri?name=value...`, keeping a query the URI already has.
pub fn with_query(uri: &str, pairs: &[(&str, String)]) -> String {
    let joiner = if uri.contains('?') { '&' } else { '?' };
    format!("{uri}{joiner}{}", encoded(pairs))
}

/// `uri#name=value...`.
pub fn with_fragment(uri: &str, pairs: &[(&str, String)]) -> String {
    format!("{uri}#{}", encoded(pairs))
}

/// Answer with a 302 to `location`.
pub fn send(ctx: &mut MessageContext, location: &str) {
    let mut response = Message::response(302);
    response.reason = "Found".into();
    response.headers.set("Location", location);
    ctx.set_response(response);
}
