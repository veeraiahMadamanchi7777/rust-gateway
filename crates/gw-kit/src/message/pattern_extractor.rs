use regex::{Regex, RegexBuilder};

/// How `{name}` and `*` match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternStyle {
    /// `{name}` and `*` match one path segment; `**` matches any depth.
    Path,
    /// `{name}` matches any text (as little as possible); `*` any text.
    Text,
}

/// A pattern with `{name}` captures, such as `/accounts/{id}` or
/// `Bearer {token}`. The whole input must match; `%` escapes a character.
#[derive(Debug, Clone)]
pub struct PatternExtractor {
    regex: Regex,
    names: Vec<String>,
    source: String,
}

impl PatternExtractor {
    pub fn new(pattern: &str, ignore_case: bool, style: PatternStyle) -> Result<Self, String> {
        let (body, names) = translate(pattern, style);
        let regex = RegexBuilder::new(&format!("^(?s:{body})$"))
            .case_insensitive(ignore_case)
            .build()
            .map_err(|e| format!("bad pattern `{pattern}`: {e}"))?;
        Ok(PatternExtractor {
            regex,
            names,
            source: pattern.to_string(),
        })
    }

    /// The pattern as written.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The capture names, in pattern order.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// Name and captured text for every `{name}`, or `None` on no match.
    pub fn extract(&self, input: &str) -> Option<Vec<(String, String)>> {
        let caps = self.regex.captures(input)?;
        let values = caps.iter().skip(1).map(|m| m.map_or("", |m| m.as_str()));
        Some(
            self.names
                .iter()
                .cloned()
                .zip(values.map(str::to_string))
                .collect(),
        )
    }
}

fn translate(pattern: &str, style: PatternStyle) -> (String, Vec<String>) {
    let (capture, star) = match style {
        PatternStyle::Path => ("([^/]+)", "[^/]+"),
        PatternStyle::Text => ("(.+?)", ".*"),
    };
    let (mut body, mut names, mut rest) = (String::new(), Vec::new(), pattern);
    while let Some(c) = rest.chars().next() {
        let close = rest.find('}').filter(|_| c == '{');
        if let Some(escaped) = rest.strip_prefix('%').and_then(|r| r.chars().next()) {
            // `%` makes the next character literal.
            body.push_str(&regex::escape(&escaped.to_string()));
            rest = &rest[1 + escaped.len_utf8()..];
        } else if let Some(close) = close {
            names.push(rest[1..close].trim().to_string());
            body.push_str(capture);
            rest = &rest[close + 1..];
        } else if rest.starts_with("**") {
            body.push_str(".*");
            rest = &rest[2..];
        } else if c == '*' {
            body.push_str(star);
            rest = &rest[1..];
        } else {
            body.push_str(&regex::escape(&rest[..c.len_utf8()]));
            rest = &rest[c.len_utf8()..];
        }
    }
    (body, names)
}
