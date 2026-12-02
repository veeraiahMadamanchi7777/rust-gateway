//! The TokenPath subset `config.json` rules are written in: an absolute
//! path of element names, each optionally narrowed by `[@attr='value']`
//! or a 1-based `[n]`, optionally ending in `@attr` (an attribute) or
//! `text()`. Anything else is refused by name rather than guessed at.

use gw_core::Element;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Narrow {
    Attr(String, String),
    Index(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Step {
    name: String,
    narrow: Vec<Narrow>,
}

/// A parsed path: the elements to reach and what of them to set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenPath {
    steps: Vec<Step>,
    /// The attribute to set; `None` sets the element's text.
    attribute: Option<String>,
}

fn narrow(text: &str, whole: &str) -> Result<Narrow, String> {
    if let Ok(index) = text.parse::<usize>() {
        return Ok(Narrow::Index(index));
    }
    let unsupported = || format!("unsupported predicate `[{text}]` in xpath `{whole}`");
    let (name, value) = text
        .strip_prefix('@')
        .and_then(|t| t.split_once('='))
        .ok_or_else(unsupported)?;
    let value = value.trim();
    let quoted = |q: char| value.strip_prefix(q).and_then(|v| v.strip_suffix(q));
    let value = quoted('\'')
        .or_else(|| quoted('"'))
        .ok_or_else(unsupported)?;
    Ok(Narrow::Attr(name.trim().to_string(), value.to_string()))
}

fn step(text: &str, whole: &str) -> Result<Step, String> {
    let (name, mut rest) = text.split_at(text.find('[').unwrap_or(text.len()));
    let plain = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':');
    if name.is_empty() || !name.chars().all(plain) {
        return Err(format!("unsupported step `{text}` in xpath `{whole}`"));
    }
    let mut narrows = Vec::new();
    while let Some(open) = rest.strip_prefix('[') {
        let (inside, after) = open
            .split_once(']')
            .ok_or_else(|| format!("unclosed `[` in xpath `{whole}`"))?;
        narrows.push(narrow(inside.trim(), whole)?);
        rest = after;
    }
    match rest.is_empty() {
        true => Ok(Step {
            name: name.to_string(),
            narrow: narrows,
        }),
        false => Err(format!("unsupported step `{text}` in xpath `{whole}`")),
    }
}

impl TokenPath {
    pub fn parse(text: &str) -> Result<TokenPath, String> {
        let path = text.trim();
        let relative = || format!("xpath `{text}` must be absolute (start with one `/`)");
        let body = path
            .strip_prefix('/')
            .filter(|b| !b.starts_with('/'))
            .ok_or_else(relative)?;
        let mut parts: Vec<&str> = body.split('/').collect();
        let mut attribute = None;
        match parts.last().copied() {
            Some("text()") => drop(parts.pop()),
            Some(last) if last.starts_with('@') => {
                attribute = Some(last[1..].to_string());
                parts.pop();
            }
            _ => {}
        }
        let steps: Result<Vec<Step>, String> = parts.iter().map(|p| step(p, text)).collect();
        let steps = steps?;
        match steps.is_empty() {
            true => Err(format!("xpath `{text}` names no element")),
            false => Ok(TokenPath { steps, attribute }),
        }
    }

    /// Set the value everywhere the path matches under `root`; returns
    /// how many places were set.
    pub fn set(&self, root: &mut Element, value: &str) -> usize {
        let Some((first, rest)) = self.steps.split_first() else {
            return 0;
        };
        // The root step has no siblings, so `[1]` is all an index can be.
        match matches(first, root, 1) {
            true => self.descend(root, rest, value),
            false => 0,
        }
    }

    fn descend(&self, at: &mut Element, rest: &[Step], value: &str) -> usize {
        let Some((next, rest)) = rest.split_first() else {
            return self.assign(at, value);
        };
        let (mut seen, mut set) = (0, 0);
        for child in at.children.iter_mut().filter(|c| c.name == next.name) {
            seen += 1;
            if matches(next, child, seen) {
                set += self.descend(child, rest, value);
            }
        }
        set
    }

    fn assign(&self, at: &mut Element, value: &str) -> usize {
        match &self.attribute {
            None => at.text = value.to_string(),
            Some(name) => match at.attrs.iter_mut().find(|(k, _)| k == name) {
                Some(found) => found.1 = value.to_string(),
                None => return 0,
            },
        }
        1
    }
}

/// Whether `element`, the `position`-th of its name, passes the step.
fn matches(step: &Step, element: &Element, position: usize) -> bool {
    let passes = |narrow: &Narrow| match narrow {
        Narrow::Attr(name, value) => element.attr(name) == Some(value.as_str()),
        Narrow::Index(index) => *index == position,
    };
    element.name == step.name && step.narrow.iter().all(passes)
}
