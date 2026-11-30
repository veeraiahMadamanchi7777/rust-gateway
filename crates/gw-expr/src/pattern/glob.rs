use super::literal;

/// Translate a glob pattern (`*` wildcard, `%` escape) to a regex body.
pub fn to_regex(pattern: &str) -> String {
    let mut out = String::new();
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        match c {
            '*' => out.push_str(".*"),
            '%' => match chars.next() {
                Some(next) => out.push_str(&literal(next)),
                None => out.push('%'),
            },
            c => out.push_str(&literal(c)),
        }
    }
    out
}
