//! Per-environment token replacement at packaging time, as the Apigee
//! Maven deploy plugin does it from `config.json`:
//!
//! ```json
//! {"configurations": [{"name": "test",
//!   "policies": [{"name": "AM-Set-Headers.xml",
//!                 "tokens": [{"xpath": "/AssignMessage/Set/Headers/Header[@name='ENV']",
//!                             "value": "test"}]}],
//!   "proxies": [...], "targets": [...]}]}
//! ```
//!
//! The configuration whose `name` is the profile is applied to the
//! bundle's files before it is zipped. See `xpath.rs` for the paths that
//! are understood.

mod xpath;

pub use xpath::TokenPath;

use crate::element::{ElementSource, XmlSource};
use crate::source::RawBundle;
use serde_json::Value;

/// The directories of a bundle `config.json` may name files in.
const SECTIONS: [&str; 3] = ["policies", "proxies", "targets"];

/// What applying a configuration did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenReport {
    /// How many values were set.
    pub replaced: usize,
    /// Rules that changed nothing: a file that is not in the bundle, or
    /// an xpath that matched no element.
    pub unmatched: Vec<String>,
}

fn configuration<'a>(config: &'a Value, profile: &str) -> Option<&'a Value> {
    let all = config["configurations"].as_array()?;
    all.iter().find(|c| c["name"].as_str() == Some(profile))
}

fn rewrite(
    bytes: &[u8],
    file: &str,
    tokens: &[Value],
    report: &mut TokenReport,
) -> Result<Vec<u8>, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("{file}: {e}"))?;
    let mut root = XmlSource.parse(text).map_err(|e| format!("{file}: {e}"))?;
    for token in tokens {
        let path = token["xpath"]
            .as_str()
            .ok_or_else(|| format!("{file}: a token has no `xpath`"))?;
        let value = match &token["value"] {
            Value::String(text) => text.clone(),
            Value::Null => return Err(format!("{file}: the token `{path}` has no `value`")),
            other => other.to_string(),
        };
        match TokenPath::parse(path)?.set(&mut root, &value) {
            0 => report
                .unmatched
                .push(format!("{file}: `{path}` matched nothing")),
            set => report.replaced += set,
        }
    }
    Ok(XmlSource.render(&root).into_bytes())
}

/// Apply the configuration named `profile` of a `config.json` to the
/// bundle's files. `Ok(None)` when it has no configuration of that name.
pub fn apply_tokens(
    raw: &mut RawBundle,
    config_json: &str,
    profile: &str,
) -> Result<Option<TokenReport>, String> {
    let config: Value =
        serde_json::from_str(config_json).map_err(|e| format!("config.json: {e}"))?;
    if !config["configurations"].is_array() {
        return Err("config.json: no `configurations` array".into());
    }
    let Some(chosen) = configuration(&config, profile) else {
        return Ok(None);
    };
    let mut report = TokenReport::default();
    for section in SECTIONS {
        for rule in chosen[section].as_array().into_iter().flatten() {
            let name = rule["name"]
                .as_str()
                .ok_or_else(|| format!("config.json: a `{section}` rule has no `name`"))?;
            let file = format!("{section}/{name}");
            let tokens = rule["tokens"].as_array().cloned().unwrap_or_default();
            let Some(bytes) = raw.files.get(&file) else {
                report.unmatched.push(format!("{file}: not in the bundle"));
                continue;
            };
            let rewritten = rewrite(bytes, &file, &tokens, &mut report)?;
            raw.files.insert(file, rewritten);
        }
    }
    Ok(Some(report))
}
