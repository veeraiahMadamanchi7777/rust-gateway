//! The message `<Source>` names, with the path and verb it is validated
//! against.

use super::faults::Failure;
use gw_core::{Message, MessageContext, Variables};
use gw_kit::MessageRef;

pub struct Subject<'a> {
    pub message: &'a Message,
    /// A response is checked against the operation's responses.
    pub response: bool,
    /// The path matched against the specification's paths.
    pub path: String,
    /// The verb, lower case, as the specification writes operations.
    pub verb: String,
}

/// Apigee's page ("What content is validated?"): a request is matched by
/// its path minus the proxy base path; a response by the path of the
/// target endpoint Apigee called.
pub fn subject<'a>(ctx: &'a MessageContext, source: &str) -> Result<Subject<'a>, Failure> {
    let reference = MessageRef::parse(source);
    let Some(message) = reference.get(ctx) else {
        return Err(match ctx.get(source) {
            Some(_) => Failure::NotAMessage,
            None => Failure::SourceUnavailable,
        });
    };
    let named = matches!(reference, MessageRef::Named(_));
    let response = reference.is_response(ctx) || (named && message.status != 0);
    let (path, verb) = match (response, named) {
        (true, _) => (target_path(ctx), ctx.request.verb.clone()),
        (false, true) => (message.path.clone(), message.verb.clone()),
        (false, false) => (proxy_path(ctx), message.verb.clone()),
    };
    Ok(Subject {
        message,
        response,
        path: rooted(path),
        verb: verb.to_ascii_lowercase(),
    })
}

fn proxy_path(ctx: &MessageContext) -> String {
    match ctx.get("proxy.pathsuffix") {
        Some(suffix) => suffix.to_string(),
        None => ctx.request.path.clone(),
    }
}

/// The path of `target.url`, or the proxy path when there is no target.
fn target_path(ctx: &MessageContext) -> String {
    let Some(url) = ctx.get("target.url").map(|v| v.to_string()) else {
        return proxy_path(ctx);
    };
    let after_scheme = url.split_once("://").map_or(url.as_str(), |(_, rest)| rest);
    let path = after_scheme.find('/').map_or("", |at| &after_scheme[at..]);
    path.split(['?', '#'])
        .next()
        .unwrap_or_default()
        .to_string()
}

fn rooted(path: String) -> String {
    if path.starts_with('/') {
        path
    } else {
        format!("/{path}")
    }
}
