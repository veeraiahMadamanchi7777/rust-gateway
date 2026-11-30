//! Pattern matching shared by conditions and, later, by policies that
//! match paths or extract values.

mod glob;
mod path;

use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternKind {
    /// `*` matches any run of characters; `%` escapes.
    Glob,
    /// A regular expression that must match the whole value.
    JavaRegex,
    /// `*` and `{name}` match one path element, `**` any number of levels.
    Path,
}

/// Compile a pattern into a regex that matches the whole input, as Java's
/// `matches()` does.
pub fn compile(kind: PatternKind, pattern: &str) -> Result<Regex, String> {
    let body = match kind {
        PatternKind::JavaRegex => pattern.to_string(),
        PatternKind::Glob => glob::to_regex(pattern),
        PatternKind::Path => path::to_regex(pattern),
    };
    Regex::new(&format!("^(?:{body})$")).map_err(|e| format!("bad pattern `{pattern}`: {e}"))
}

/// Escape one literal character for use inside a regex.
fn literal(c: char) -> String {
    regex::escape(c.encode_utf8(&mut [0; 4]))
}
