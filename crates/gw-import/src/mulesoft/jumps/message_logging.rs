//! MuleSoft `message-logging` to MessageLogging: one policy per logging
//! item and section, before the backend call (`firstSection`) or after
//! the response (`secondSection`); both default to false, as documented,
//! and the `category` is written before the message. MuleSoft writes to
//! the gateway's own log, so the message goes to this gateway's standard
//! output. A message
//! that is DataWeave beyond reading one request value is not translated:
//! the item is named in the report with its expression.

use super::super::expr;
use super::nested;
use crate::prelude::*;

fn level(text: &str, item: &str, out: &mut Out) -> &'static str {
    match text.to_uppercase().as_str() {
        "INFO" => "INFO",
        "WARN" => "WARN",
        "ERROR" => "ERROR",
        other => {
            out.approximated(format!("item `{item}`: the level {other} is logged as INFO"));
            "INFO"
        }
    }
}

/// The stages an item logs at: before the backend call, after the
/// response, or neither (both sections default to false).
fn stages(data: &mut Fields, name: &str, out: &mut Out) -> Vec<Stage> {
    let mut stages = Vec::new();
    if data.bool("firstSection").unwrap_or(false) {
        stages.push(Stage::Request);
    }
    if data.bool("secondSection").unwrap_or(false) {
        stages.push(Stage::Log);
    }
    let condition = data.string("conditional");
    if let Some(condition) = condition.filter(|c| !matches!(c.as_str(), "true" | "#[true]")) {
        out.approximated(format!(
            "item `{name}`: the condition `{condition}` is not translated; it logs every call"
        ));
    }
    stages
}

/// One logging item: its message template and the stages it logs at.
fn item(mut item: Fields, out: &mut Out) -> Result<(), Skip> {
    let name = item.string("itemName").unwrap_or_default();
    let mut data = item.object("itemData").unwrap_or_default();
    let message = data.string("message").unwrap_or_default();
    let level = level(&data.string("level").unwrap_or("INFO".into()), &name, out);
    let stages = stages(&mut data, &name, out);
    let category = data.string("category");
    nested::done(out, "loggingConfiguration", &item)?;
    nested::done(out, "itemData", &data)?;
    let template = match expr::template(&message) {
        Ok(template) => match category {
            Some(category) => format!("{category} {template}"),
            None => template,
        },
        Err(reason) => {
            out.approximated(format!("item `{name}` is not logged: {reason}"));
            return Ok(());
        }
    };
    for stage in stages {
        out.policy(stage, "MessageLogging", |p| {
            p.path("Stdout/Message").text(&template);
            p.child("logLevel").text(level);
        });
    }
    Ok(())
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let items = nested::objects(cfg, "loggingConfiguration")?;
    if items.is_empty() {
        return Err(Skip::because("`loggingConfiguration` lists no item"));
    }
    out.approximated(
        "messages go to the gateway's standard output (`<Stdout>`, this gateway's own); \
         on Apigee itself, log to Syslog instead",
    );
    for fields in items {
        item(fields, out)?;
    }
    Ok(())
}
