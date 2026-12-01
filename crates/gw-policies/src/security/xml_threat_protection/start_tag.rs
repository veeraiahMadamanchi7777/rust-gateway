//! The namespaces an element defines itself, read from its start tag.
//! The parser reports the namespaces in scope, inherited ones included,
//! so the definitions are taken from the text.

/// One `xmlns` or `xmlns:prefix` attribute: the prefix (empty for the
/// default namespace) and the URI as written.
#[derive(Debug, PartialEq, Eq)]
pub struct Definition<'a> {
    pub prefix: &'a str,
    pub uri: &'a str,
}

fn definition<'a>(name: &'a str, uri: &'a str) -> Option<Definition<'a>> {
    let prefix = match name {
        "xmlns" => "",
        other => other.strip_prefix("xmlns:")?,
    };
    Some(Definition { prefix, uri })
}

/// The next `name="value"` of a start tag and what follows it. `None`
/// at the end of the tag. The text is known to be well formed.
fn attribute(rest: &str) -> Option<((&str, &str), &str)> {
    let (name, rest) = rest.trim_start().split_once('=')?;
    if name.contains(['>', '/']) {
        return None;
    }
    let rest = rest.trim_start();
    let quote = rest.chars().next()?;
    let (value, rest) = rest[quote.len_utf8()..].split_once(quote)?;
    Some(((name.trim_end(), value), rest))
}

/// The namespace definitions in the start tag that `element` begins
/// with (`<name attr="value" ...>`).
pub fn definitions(element: &str) -> Vec<Definition<'_>> {
    let name_end = element.find(|c: char| c.is_whitespace() || c == '>' || c == '/');
    let mut rest = &element[name_end.unwrap_or(element.len())..];
    let mut found = Vec::new();
    while let Some(((name, value), after)) = attribute(rest) {
        found.extend(definition(name, value));
        rest = after;
    }
    found
}
