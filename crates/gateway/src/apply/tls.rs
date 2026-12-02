//! One environment's keystores, aliases and references, in that order
//! (a reference must name a keystore that exists, an alias goes into
//! one). As the Maven config plugin's samples keep them:
//!
//! ```text
//! keystores.json  [{ name }]
//! aliases.json    [{ alias, keystorename, format, certFilePath, keyFilePath, password }]
//! references.json [Reference]
//! ```
//!
//! Only `format: keycertfile` aliases are applied; the others are named
//! as not applied. An alias that exists is replaced (left as it is with
//! `create`).

use super::Writer;
use super::{name_of, upsert, Config, Counts, Section};
use crate::client::ok;
use reqwest::Method;
use serde_json::Value;

/// What one environment's TLS entities came to.
pub struct Outcome {
    pub counts: Counts,
    pub skipped: Vec<String>,
}

pub async fn apply(
    client: &Writer<'_>,
    config: &Config,
    env: &str,
    section: &Section,
) -> Result<Outcome, String> {
    let keystores = section.items("keystores");
    let collection = format!("/environments/{env}/keystores");
    for keystore in &keystores {
        let created = client
            .call(Method::POST, &collection, Some(keystore))
            .await?;
        if created.0 != 409 {
            let name = name_of(keystore, "name")?;
            ok(&format!("create keystore {name}"), created)?;
        }
    }
    let (aliases, skipped) = aliases(client, config, env, section).await?;
    let references = section.items("references");
    for reference in &references {
        let collection = format!("/environments/{env}/references");
        upsert(client, &collection, &name_of(reference, "name")?, reference).await?;
    }
    let counts = vec![
        (format!("{env} keystores"), keystores.len()),
        (format!("{env} aliases"), aliases),
        (format!("{env} references"), references.len()),
    ];
    Ok(Outcome { counts, skipped })
}

async fn aliases(
    client: &Writer<'_>,
    config: &Config,
    env: &str,
    section: &Section,
) -> Result<(usize, Vec<String>), String> {
    let (mut applied, mut skipped) = (0, Vec::new());
    for alias in section.items("aliases") {
        let name = name_of(&alias, "alias")?;
        let format = alias["format"].as_str().unwrap_or_default();
        if format != "keycertfile" {
            let shown = if format.is_empty() { "(none)" } else { format };
            skipped.push(format!(
                "environment {env} alias {name}: format {shown} is not supported by this gateway"
            ));
            continue;
        }
        upload(client, config, env, &name, &alias).await?;
        applied += 1;
    }
    Ok((applied, skipped))
}

/// The file an entry names under `field`, if it names one.
fn file(config: &Config, alias: &Value, field: &str) -> Result<Option<Vec<u8>>, String> {
    match alias[field].as_str().filter(|p| !p.is_empty()) {
        Some(path) => config.file(path).map(Some),
        None => Ok(None),
    }
}

async fn upload(
    client: &Writer<'_>,
    config: &Config,
    env: &str,
    name: &str,
    alias: &Value,
) -> Result<(), String> {
    let keystore = name_of(alias, "keystorename")?;
    let cert = file(config, alias, "certFilePath")?;
    let cert = cert.ok_or_else(|| format!("alias {name} has no certFilePath"))?;
    let mut files = vec![("certFile", cert)];
    if let Some(key) = file(config, alias, "keyFilePath")? {
        files.push(("keyFile", key));
    }
    let texts: Vec<(&'static str, String)> = match alias["password"].as_str() {
        Some(password) => vec![("password", password.to_string())],
        None => Vec::new(),
    };
    let base = format!("/environments/{env}/keystores/{keystore}/aliases");
    let path = format!("{base}?alias={name}&format=keycertfile");
    let mut created = client.form(&path, files.clone(), texts.clone()).await?;
    if created.0 == 409 && !client.replace {
        return Ok(());
    }
    if created.0 == 409 {
        let one = format!("{base}/{name}");
        let gone = client.call(Method::DELETE, &one, None).await?;
        ok(&format!("replace alias {name}"), gone)?;
        created = client.form(&path, files, texts).await?;
    }
    ok(&format!("create alias {name}"), created).map(|_| ())
}
