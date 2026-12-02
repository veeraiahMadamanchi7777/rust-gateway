//! The plain input: one API, or a list of them, each a name, a base path
//! and an upstream URL (what `tools/migration/migrate.py generic` read).
//!
//! ```yaml
//! name: orders
//! base_path: /orders
//! upstream: https://orders.internal.example.com/v1
//! ```

use crate::model::{Api, Export, Route, Upstream};
use crate::report::{Entry, Report};
use serde_json::Value;

const FIELDS: [&str; 3] = ["name", "base_path", "upstream"];

fn text<'a>(item: &'a Value, field: &str) -> Result<&'a str, String> {
    let found = item[field].as_str().filter(|t| !t.is_empty());
    found.ok_or_else(|| format!("an API has no `{field}`"))
}

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    let first = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
    first && chars.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn valid_path(path: &str) -> bool {
    let segment = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    path == "/" || (path.starts_with('/') && path[1..].split('/').all(segment))
}

fn valid_url(url: &str) -> bool {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"));
    let host = rest.map(|r| r.split(['/', '?', '#']).next().unwrap_or_default());
    let plain = !url.contains(['?', '#', '@', ' ', '<', '>']);
    plain && host.is_some_and(|h| !h.is_empty())
}

fn api(item: &Value) -> Result<Api, String> {
    let object = item.as_object().ok_or("an API must be a mapping")?;
    if let Some(extra) = object.keys().find(|k| !FIELDS.contains(&k.as_str())) {
        return Err(format!("an API has the unsupported field `{extra}`"));
    }
    let (name, base_path, upstream) = (
        text(item, "name")?,
        text(item, "base_path")?,
        text(item, "upstream")?,
    );
    if !valid_name(name) {
        return Err(format!("`{name}` is not a valid proxy name"));
    }
    if !valid_path(base_path) {
        return Err(format!("`{base_path}` is not a literal base path"));
    }
    if !valid_url(upstream) {
        return Err(format!("`{upstream}` is not an http(s) URL without query"));
    }
    let route = Route {
        name: "default".into(),
        paths: vec![base_path.to_string()],
        strip_path: true,
        ..Route::default()
    };
    Ok(Api {
        name: name.to_string(),
        routes: vec![route],
        upstream: Upstream::Url(upstream.to_string()),
        properties: Vec::new(),
    })
}

/// The export and its report entries.
pub fn read(doc: &Value) -> Result<(Export, Report), String> {
    let items = match doc {
        Value::Array(items) => items.clone(),
        other => vec![other.clone()],
    };
    let mut export = Export::default();
    let mut report = Report::default();
    for item in &items {
        let api = api(item)?;
        report.add(Entry::with_notes(format!("API `{}`", api.name), vec![]));
        export.apis.push(api);
    }
    Ok((export, report))
}
