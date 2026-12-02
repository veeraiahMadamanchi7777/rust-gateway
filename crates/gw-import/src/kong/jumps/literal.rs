//! Text Kong sends as written, in an Apigee `<Payload>`, where `{...}`
//! would name a variable: the payload gets variable delimiters
//! (`variablePrefix`, `variableSuffix`) that do not occur in the text.

use crate::prelude::*;

const DELIMITERS: [(&str, &str); 4] = [("@", "#"), ("^", "~"), ("%%", "%%"), ("[[", "]]")];

/// `<Payload>` under `parent` holding `text` as it is.
pub fn payload(parent: &mut Node, content_type: Option<&str>, text: &str) -> Result<(), Skip> {
    let free = DELIMITERS
        .iter()
        .find(|(p, s)| !text.contains(p) && !text.contains(s));
    let (prefix, suffix) = free.ok_or(Skip::because(
        "the body holds every variable delimiter this kit can choose; write the payload by hand",
    ))?;
    let payload = parent.child("Payload");
    if let Some(content_type) = content_type {
        payload.attr("contentType", content_type);
    }
    payload
        .attr("variablePrefix", *prefix)
        .attr("variableSuffix", *suffix)
        .text(text);
    Ok(())
}
