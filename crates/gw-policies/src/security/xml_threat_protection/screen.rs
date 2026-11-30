//! Parses a payload and screens it, giving the fault to raise and the
//! reason for its fault string.

use super::limits::Limits;
use super::scan::scan;
use super::{EXECUTION_FAILED, INVALID_XML_PAYLOAD};
use gw_kit::FaultSpec;
use roxmltree::{Document, Error};

pub type Rejected = (FaultSpec, String);

/// The line a document type declaration starts on.
fn doctype_line(text: &str) -> usize {
    let before = text.find("<!DOCTYPE").map_or("", |at| &text[..at]);
    before.matches('\n').count() + 1
}

/// A payload with no content has nothing to screen. A document type
/// declaration is refused whatever the limits: entity definitions are
/// what expansion attacks are made of, and the parser does not read them.
pub fn screen(body: &[u8], limits: &Limits) -> Result<(), Rejected> {
    if body.is_empty() {
        return Ok(());
    }
    let invalid = |reason: String| {
        let reason = format!("Invalid XML payload: {reason}");
        (INVALID_XML_PAYLOAD, reason)
    };
    let text = std::str::from_utf8(body).map_err(|e| invalid(e.to_string()))?;
    let document = match Document::parse(text) {
        Ok(document) => document,
        Err(Error::DtdDetected) => {
            let line = doctype_line(text);
            let reason = format!("Document type declaration is not allowed at line {line}");
            return Err((EXECUTION_FAILED, reason));
        }
        Err(other) => return Err(invalid(other.to_string())),
    };
    scan(&document, limits).map_err(|violation| {
        let reason = format!("{} at line {}", violation.reason, violation.line);
        (EXECUTION_FAILED, reason)
    })
}
