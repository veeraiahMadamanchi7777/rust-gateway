//! Parses a payload and screens it, giving the fault to raise and the
//! reason for its fault string.

use super::depth_guard::too_deep;
use super::limits::Limits;
use super::scan::scan;
use super::{EXECUTION_FAILED, INVALID_XML_PAYLOAD};
use gw_kit::Refusal;
use roxmltree::{Document, Error};

pub type Rejected = Refusal;

/// The parser descends one call per open element. Up to this depth it
/// runs where the policy runs.
const INLINE_DEPTH: usize = 64;
/// Deeper payloads are parsed on a thread with a stack of this size.
const DEEP_STACK: usize = 32 * 1024 * 1024;
/// Beyond this depth a payload is refused whatever `<NodeDepth>` says:
/// no stack is deep enough for every payload.
pub const MAX_DEPTH: usize = 1000;

/// The line of the text that byte `at` is on.
fn line_at(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

fn failed(reason: &str, line: usize) -> Rejected {
    EXECUTION_FAILED.with(&[&format!("{reason} at line {line}")])
}

/// A document type declaration is refused whatever the limits: entity
/// definitions are what expansion attacks are made of, and the parser
/// does not read them.
fn parse_and_scan(text: &str, limits: &Limits) -> Result<(), Rejected> {
    let document = match Document::parse(text) {
        Ok(document) => document,
        Err(Error::DtdDetected) => {
            let line = line_at(text, text.find("<!DOCTYPE").unwrap_or(0));
            return Err(failed("Document type declaration is not allowed", line));
        }
        Err(other) => {
            let reason = format!("Invalid XML payload: {other}");
            return Err(INVALID_XML_PAYLOAD.with(&[&reason]));
        }
    };
    scan(&document, limits).map_err(|v| failed(v.reason, v.line as usize))
}

fn on_a_deep_stack(text: &str, limits: &Limits) -> Result<(), Rejected> {
    let unavailable = || failed("Exceeded node depth", 1);
    std::thread::scope(|scope| {
        let builder = std::thread::Builder::new().stack_size(DEEP_STACK);
        let worker = builder.spawn_scoped(scope, || parse_and_scan(text, limits));
        let outcome = worker.map_err(|_| unavailable())?.join();
        outcome.map_err(|_| unavailable())?
    })
}

/// A payload with no content has nothing to screen.
pub fn screen(body: &[u8], limits: &Limits) -> Result<(), Rejected> {
    if body.is_empty() {
        return Ok(());
    }
    let text = std::str::from_utf8(body).map_err(|e| {
        let reason = format!("Invalid XML payload: {e}");
        INVALID_XML_PAYLOAD.with(&[&reason])
    })?;
    if let Some(at) = too_deep(text, MAX_DEPTH) {
        return Err(failed("Exceeded node depth", line_at(text, at)));
    }
    match too_deep(text, INLINE_DEPTH) {
        None => parse_and_scan(text, limits),
        Some(_) => on_a_deep_stack(text, limits),
    }
}
