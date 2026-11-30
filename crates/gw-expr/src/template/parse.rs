use super::{Arg, Segment};
use crate::functions;

/// Split template source into literal text and references.
pub fn segments(source: &str) -> Result<Vec<Segment>, String> {
    let mut out = Vec::new();
    let mut literal = String::new();
    let mut rest = source;
    while let Some(open) = rest.find('{') {
        literal.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let found = match after.find('}') {
            Some(close) => reference(&after[..close])?.map(|segment| (segment, close)),
            None => None,
        };
        match found {
            Some((segment, close)) => {
                flush(&mut literal, &mut out);
                out.push(segment);
                rest = &after[close + 1..];
            }
            // Not a reference: keep the brace as literal text.
            None => {
                literal.push('{');
                rest = after;
            }
        }
    }
    literal.push_str(rest);
    flush(&mut literal, &mut out);
    Ok(out)
}

fn flush(literal: &mut String, out: &mut Vec<Segment>) {
    if !literal.is_empty() {
        out.push(Segment::Literal(std::mem::take(literal)));
    }
}

/// Parse the text between braces. `Ok(None)` means it is not a reference.
fn reference(inner: &str) -> Result<Option<Segment>, String> {
    if let Some(open) = inner.find('(') {
        return function_call(&inner[..open], &inner[open + 1..]);
    }
    let (name, default) = match inner.split_once(':') {
        Some((name, default)) => (name, Some(default.to_string())),
        None => (inner, None),
    };
    Ok(is_var_name(name).then(|| Segment::Var {
        name: name.to_string(),
        default,
    }))
}

fn function_call(name: &str, after_paren: &str) -> Result<Option<Segment>, String> {
    let well_formed = is_var_name(name) && !name.contains('.');
    let (Some(arg_text), true) = (after_paren.strip_suffix(')'), well_formed) else {
        return Ok(None);
    };
    let Some(args) = arguments(arg_text) else {
        return Ok(None);
    };
    match functions::lookup(name) {
        Some(call) => Ok(Some(Segment::Func { call, args })),
        None => Err(format!("unknown function `{name}`")),
    }
}

fn is_var_name(text: &str) -> bool {
    let mut chars = text.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

/// Arguments are comma separated; string literals are in single quotes.
/// Spaces are not allowed outside literals. `None` means malformed.
fn arguments(text: &str) -> Option<Vec<Arg>> {
    let mut args = Vec::new();
    if text.is_empty() {
        return Some(args);
    }
    let (mut current, mut quoted, mut literal) = (String::new(), false, false);
    for c in text.chars() {
        match c {
            '\'' => {
                quoted = !quoted;
                literal = true;
            }
            ',' if !quoted => {
                args.push(argument(std::mem::take(&mut current), literal)?);
                literal = false;
            }
            c if c.is_whitespace() && !quoted => return None,
            c => current.push(c),
        }
    }
    if quoted {
        return None;
    }
    args.push(argument(current, literal)?);
    Some(args)
}

fn argument(text: String, literal: bool) -> Option<Arg> {
    if literal || text.parse::<f64>().is_ok() {
        Some(Arg::Literal(text))
    } else if is_var_name(&text) {
        Some(Arg::Var(text))
    } else {
        None
    }
}
