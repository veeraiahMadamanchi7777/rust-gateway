//! A small JSONPath: `$`, `.name`, `['name']`, `[n]`, `[*]`, `.*` and
//! `..name`. Enough to point at values in a payload; no filters.

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
enum Step {
    Child(String),
    Index(usize),
    All,
    Descendant(String),
}

/// A parsed path, ready to select values from a document.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonPath(Vec<Step>);

fn bracket(inner: &str) -> Result<Step, String> {
    let inner = inner.trim();
    if inner == "*" {
        return Ok(Step::All);
    }
    let quoted = inner.trim_matches(|c| c == '\'' || c == '"');
    match (quoted.len() != inner.len(), inner.parse()) {
        (true, _) => Ok(Step::Child(quoted.to_string())),
        (false, Ok(index)) => Ok(Step::Index(index)),
        (false, Err(_)) => Err(format!("unsupported selector [{inner}]")),
    }
}

/// Split off a leading name: everything up to the next `.` or `[`.
fn name(text: &str) -> (&str, &str) {
    let end = text.find(['.', '[']).unwrap_or(text.len());
    text.split_at(end)
}

impl JsonPath {
    pub fn parse(source: &str) -> Result<JsonPath, String> {
        let mut rest = source
            .trim()
            .strip_prefix('$')
            .ok_or("a JSONPath starts with $")?;
        let mut steps = Vec::new();
        while !rest.is_empty() {
            if let Some(after) = rest.strip_prefix('[') {
                let (inner, tail) = after.split_once(']').ok_or("missing ]")?;
                steps.push(bracket(inner)?);
                rest = tail;
                continue;
            }
            let (descend, after) = match rest.strip_prefix("..") {
                Some(after) => (true, after),
                None => (false, rest.strip_prefix('.').ok_or("expected . or [")?),
            };
            let (found, tail) = name(after);
            steps.push(match (descend, found) {
                (_, "") => return Err("empty name".into()),
                (true, found) => Step::Descendant(found.to_string()),
                (false, "*") => Step::All,
                (false, found) => Step::Child(found.to_string()),
            });
            rest = tail;
        }
        Ok(JsonPath(steps))
    }

    /// Every value the path points at.
    pub fn select<'a>(&self, document: &'a Value) -> Vec<&'a Value> {
        let mut current = vec![document];
        for step in &self.0 {
            current = current
                .into_iter()
                .flat_map(|value| apply(step, value))
                .collect();
        }
        current
    }
}

fn apply<'a>(step: &Step, value: &'a Value) -> Vec<&'a Value> {
    match (step, value) {
        (Step::Child(name), Value::Object(map)) => map.get(name).into_iter().collect(),
        (Step::Index(index), Value::Array(items)) => items.get(*index).into_iter().collect(),
        (Step::All, Value::Array(items)) => items.iter().collect(),
        (Step::All, Value::Object(map)) => map.values().collect(),
        (Step::Descendant(name), _) => {
            let mut found = Vec::new();
            descend(name, value, &mut found);
            found
        }
        _ => Vec::new(),
    }
}

fn descend<'a>(name: &str, value: &'a Value, found: &mut Vec<&'a Value>) {
    let children: Vec<&Value> = match value {
        Value::Object(map) => {
            found.extend(map.get(name));
            map.values().collect()
        }
        Value::Array(items) => items.iter().collect(),
        _ => Vec::new(),
    };
    for child in children {
        descend(name, child, found);
    }
}
