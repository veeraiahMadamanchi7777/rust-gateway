//! Raw inner content. Some elements hold content that belongs to the
//! message, not to the configuration: a `<Payload>` may contain a whole
//! XML document. The element tree alone loses its whitespace, comments,
//! CDATA sections and the order of differently named siblings, so the
//! loaders also keep the inner text of these elements as it was written
//! (`Element::raw`).

use super::{ElementError, ElementSource, XmlSource};
use gw_core::Element;

/// The elements whose inner content is kept as written.
const CONTENT_ELEMENTS: [&str; 1] = ["Payload"];

/// The raw content to keep for an element, given its source text from
/// `<Name ...>` to `</Name>`. Kept only when the content has child
/// elements (plain text is exact in `Element::text` already) and can be
/// read back on its own.
pub fn raw_content(name: &str, has_children: bool, source: &str) -> Option<String> {
    if !has_children || !CONTENT_ELEMENTS.contains(&name) {
        return None;
    }
    let inner = inner_text(source)?.trim();
    parse_fragment(inner).ok().map(|_| inner.to_string())
}

/// What is between the start tag and the end tag.
fn inner_text(source: &str) -> Option<&str> {
    let start = start_tag_end(source)?;
    let end = source.rfind("</")?;
    source.get(start..end)
}

/// The index after the `>` that closes the start tag; a `>` inside a
/// quoted attribute value does not count.
fn start_tag_end(source: &str) -> Option<usize> {
    let mut quote = None;
    for (index, c) in source.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(open), c) if c == open => quote = None,
            (None, '>') => return Some(index + 1),
            _ => {}
        }
    }
    None
}

/// Read raw content back into the text and children it stands for.
pub fn parse_fragment(raw: &str) -> Result<Element, ElementError> {
    let wrapped = format!("<Raw>{raw}</Raw>");
    let mut element = XmlSource.parse(&wrapped)?;
    element.raw = None;
    Ok(element)
}
