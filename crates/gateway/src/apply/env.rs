//! One environment: the environment itself, target servers, key value
//! maps and (last of all) flow hooks.

use super::Writer;
use super::{name_of, upsert, Counts, Section};
use crate::client::ok;
use reqwest::Method;
use serde_json::{json, Value};

/// Create the environment when missing, then its target servers and maps.
pub async fn apply(client: &Writer<'_>, env: &str, section: &Section) -> Result<Counts, String> {
    let body = json!({ "name": env });
    let created = client.call(Method::POST, "/environments", Some(&body));
    let created = created.await?;
    if created.0 != 409 {
        ok(&format!("create environment {env}"), created)?;
    }
    let servers = section.items("targetServers");
    for server in &servers {
        let collection = format!("/environments/{env}/targetservers");
        upsert(client, &collection, &name_of(server, "name")?, server).await?;
    }
    let prefix = format!("/environments/{env}/keyvaluemaps");
    let maps = super::kvms::apply(client, section, &prefix).await?;
    Ok(vec![
        (format!("{env} target servers"), servers.len()),
        (format!("{env} kvms"), maps),
    ])
}

/// The hook point of a flow hook entry: `flowHookPoint` in the
/// multi-file sample, `name` in the plugin's `edge.json` sample.
fn point(hook: &Value) -> Result<String, String> {
    name_of(hook, "flowHookPoint").or_else(|_| name_of(hook, "name"))
}

/// `continueOnError` as a boolean; the samples write it as a string.
fn body(hook: &Value, point: &str) -> Value {
    let lenient = match &hook["continueOnError"] {
        Value::String(text) => json!(text.eq_ignore_ascii_case("true")),
        other => other.clone(),
    };
    let mut body = hook.clone();
    body["flowHookPoint"] = json!(point);
    if !lenient.is_null() {
        body["continueOnError"] = lenient;
    }
    body
}

/// Whether a shared flow is attached at the hook point already.
async fn attached(client: &Writer<'_>, at: &str) -> Result<bool, String> {
    let (status, hook) = client.call(Method::GET, at, None).await?;
    Ok(status == 200 && !hook["sharedFlow"].as_str().unwrap_or_default().is_empty())
}

pub async fn apply_hooks(
    client: &Writer<'_>,
    env: &str,
    section: &Section,
) -> Result<(String, usize), String> {
    let hooks = section.items("flowhooks");
    for hook in &hooks {
        let point = point(hook)?;
        let at = format!("/environments/{env}/flowhooks/{point}");
        if !client.replace && attached(client, &at).await? {
            continue;
        }
        let body = body(hook, &point);
        let attached = client.call(Method::PUT, &at, Some(&body)).await?;
        ok(&format!("flow hook {point}"), attached)?;
    }
    Ok((format!("{env} flow hooks"), hooks.len()))
}
