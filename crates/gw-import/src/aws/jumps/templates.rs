//! VTL mapping templates. Only the ones that pass the body through are
//! translated (they need nothing); any other template is code, copied
//! into the report as not translated (MIGRATION-KITS.md, rule 4).

use crate::prelude::*;
use serde_json::Value;

const PASSTHROUGH: [&str; 4] = ["", "$input.body", "$input.json('$')", "$input.json(\"$\")"];

/// A template copied into the report, on one line.
pub fn quoted(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    format!("`{}`", lines.join(" "))
}

/// Refuse a template that does more than pass the body through.
pub fn passthrough_only(templates: &Value, what: &str) -> Result<(), Skip> {
    for (content_type, template) in templates.as_object().into_iter().flatten() {
        let text = template.as_str().unwrap_or_default();
        if !PASSTHROUGH.contains(&text.trim()) {
            return Err(Skip::because(format!(
                "the {what} mapping template for `{content_type}` is VTL code, not translated; \
                 write it by hand as AssignMessage or JavaScript: {}",
                quoted(text)
            )));
        }
    }
    Ok(())
}

/// The request templates of an integration.
pub fn request(cfg: &mut Fields) -> Result<(), Skip> {
    let templates = cfg.value("requestTemplates").unwrap_or_default();
    passthrough_only(&templates, "request")
}
