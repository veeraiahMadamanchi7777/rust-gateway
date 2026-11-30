//! Keystores, their aliases and references of an environment
//! (`keystores`, `aliases`, `references`), in that order: an alias
//! needs its keystore, a reference names a keystore.

use super::{name_of, upsert, Config, Counts, Section};
use crate::client::{ok, MgmtClient};
use reqwest::Method;
use serde_json::Value;

async fn keystore(client: &MgmtClient, env: &str, item: &Value) -> Result<(), String> {
    let name = name_of(item, "name")?;
    let collection = format!("/environments/{env}/keystores");
    let created = client.call(Method::POST, &collection, Some(item)).await?;
    match created.0 {
        409 => Ok(()),
        _ => ok(&format!("create keystore {name}"), created).map(|_| ()),
    }
}

/// An alias from PEM files (`format: keycertfile`): `certFilePath`, and
/// `keyFilePath` unless the keystore is a truststore. An alias that
/// exists has its certificate replaced.
async fn key_cert(
    client: &MgmtClient,
    config: &Config,
    aliases: &str,
    item: &Value,
) -> Result<(), String> {
    let alias = name_of(item, "alias")?;
    let cert = config.file(&name_of(item, "certFilePath")?)?;
    let mut files = vec![("certFile", cert.clone())];
    if let Some(path) = item["keyFilePath"].as_str() {
        files.push(("keyFile", config.file(path)?));
    }
    let password = item["password"]
        .as_str()
        .map(|p| ("password", p.to_string()));
    let at = format!("{aliases}?alias={alias}&format=keycertfile");
    let created = client
        .form(&at, files, password.into_iter().collect())
        .await?;
    if created.0 != 409 {
        return ok(&format!("create alias {alias}"), created).map(|_| ());
    }
    let at = format!("{aliases}/{alias}?ignoreExpiryValidation=false");
    let replaced = client.upload(Method::PUT, &at, cert).await?;
    ok(&format!("update alias {alias}"), replaced).map(|_| ())
}

async fn alias(
    client: &MgmtClient,
    config: &Config,
    env: &str,
    item: &Value,
) -> Result<(), String> {
    let store = name_of(item, "keystorename")?;
    let aliases = format!("/environments/{env}/keystores/{store}/aliases");
    match item["format"].as_str().unwrap_or_default() {
        "keycertfile" => key_cert(client, config, &aliases, item).await,
        other => {
            let alias = name_of(item, "alias")?;
            Err(format!(
                "alias {alias}: format `{other}` is not supported by this gateway; use keycertfile"
            ))
        }
    }
}

pub async fn apply(
    client: &MgmtClient,
    config: &Config,
    env: &str,
    section: &Section,
) -> Result<Counts, String> {
    let keystores = section.items("keystores");
    for item in &keystores {
        keystore(client, env, item).await?;
    }
    let aliases = section.items("aliases");
    for item in &aliases {
        alias(client, config, env, item).await?;
    }
    let references = section.items("references");
    for item in &references {
        let collection = format!("/environments/{env}/references");
        upsert(client, &collection, &name_of(item, "name")?, item).await?;
    }
    Ok(vec![
        (format!("{env} keystores"), keystores.len()),
        (format!("{env} aliases"), aliases.len()),
        (format!("{env} references"), references.len()),
    ])
}
