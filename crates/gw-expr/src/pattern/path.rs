use super::literal;

const ONE_ELEMENT: &str = "[^/]+";

/// Translate a path expression to a regex body: `*` and `{name}` match one
/// path element, `**` matches any number of levels, `%` escapes.
pub fn to_regex(pattern: &str) -> String {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        i += match chars[i] {
            '*' if chars.get(i + 1) == Some(&'*') => push(&mut out, ".*", 2),
            '*' => push(&mut out, ONE_ELEMENT, 1),
            '{' => match chars[i..].iter().position(|&c| c == '}') {
                Some(end) => push(&mut out, ONE_ELEMENT, end + 1),
                None => push(&mut out, "\\{", 1),
            },
            '%' if i + 1 < chars.len() => push(&mut out, &literal(chars[i + 1]), 2),
            c => push(&mut out, &literal(c), 1),
        };
    }
    out
}

/// Append `text` and report how many pattern characters were consumed.
fn push(out: &mut String, text: &str, consumed: usize) -> usize {
    out.push_str(text);
    consumed
}
