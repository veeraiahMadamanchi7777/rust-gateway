//! A look at the nesting of a payload before it is parsed. The parser
//! descends one call per open element, so a payload nested deeply enough
//! would exhaust the stack; such a payload is turned away from its text
//! alone. The count is never lower than the parser's.

/// What a piece of markup does to the nesting.
enum Markup {
    Open,
    Close,
    /// A self-closing element: one level deeper while it is read.
    Leaf,
    /// A comment, CDATA section, processing instruction or declaration.
    Other,
}

/// The length of a start tag: up to the `>` outside quotes.
fn tag_end(tag: &str) -> usize {
    let mut quote = None;
    for (at, byte) in tag.bytes().enumerate() {
        match (quote, byte) {
            (None, b'>') => return at + 1,
            (None, b'"' | b'\'') => quote = Some(byte),
            (Some(open), _) if open == byte => quote = None,
            _ => {}
        }
    }
    tag.len()
}

/// The markup that `rest` starts with (at a `<`) and its length.
fn markup(rest: &str) -> (Markup, usize) {
    let until = |end: &str| rest.find(end).map_or(rest.len(), |at| at + end.len());
    let skipped = [
        ("<!--", "-->"),
        ("<![CDATA[", "]]>"),
        ("<?", "?>"),
        ("<!", ">"),
    ];
    for (start, end) in skipped {
        if rest.starts_with(start) {
            return (Markup::Other, until(end));
        }
    }
    if rest.starts_with("</") {
        return (Markup::Close, until(">"));
    }
    let length = tag_end(rest);
    match rest[..length].ends_with("/>") {
        true => (Markup::Leaf, length),
        false => (Markup::Open, length),
    }
}

/// Where the first element nested deeper than `cap` starts, if any.
pub fn too_deep(text: &str, cap: usize) -> Option<usize> {
    let (mut depth, mut at) = (0_usize, 0);
    while let Some(found) = text[at..].find('<') {
        let start = at + found;
        let (kind, length) = markup(&text[start..]);
        match kind {
            Markup::Open | Markup::Leaf if depth >= cap => return Some(start),
            Markup::Open => depth += 1,
            Markup::Close => depth = depth.saturating_sub(1),
            Markup::Leaf | Markup::Other => {}
        }
        at = start + length;
    }
    None
}
