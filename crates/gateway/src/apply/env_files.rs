//! Resource files and caches of an environment (`resourcefiles`,
//! `caches`).

use super::{name_of, Config, Counts, Section};
use crate::client::{ok, MgmtClient};
use reqwest::Method;
use serde_json::Value;

/// `{name, type, file}`: the file's content is uploaded under the name.
async fn resource(
    client: &MgmtClient,
    config: &Config,
    env: &str,
    item: &Value,
) -> Result<(), String> {
    let (name, kind) = (name_of(item, "name")?, name_of(item, "type")?);
    let content = config.file(&name_of(item, "file")?)?;
    let collection = format!("/environments/{env}/resourcefiles");
    let at = format!("{collection}?type={kind}&name={name}");
    let created = client.upload(Method::POST, &at, content.clone()).await?;
    if created.0 != 409 {
        return ok(&format!("create resource file {kind}/{name}"), created).map(|_| ());
    }
    let at = format!("{collection}/{kind}/{name}");
    let replaced = client.upload(Method::PUT, &at, content).await?;
    ok(&format!("update resource file {kind}/{name}"), replaced).map(|_| ())
}

/// A cache is created by name; one that exists is left as it is.
async fn cache(client: &MgmtClient, env: &str, item: &Value) -> Result<(), String> {
    let name = name_of(item, "name")?;
    let collection = format!("/environments/{env}/caches");
    let created = client.call(Method::POST, &collection, Some(item)).await?;
    match created.0 {
        409 => Ok(()),
        _ => ok(&format!("create cache {name}"), created).map(|_| ()),
    }
}

pub async fn apply(
    client: &MgmtClient,
    config: &Config,
    env: &str,
    section: &Section,
) -> Result<Counts, String> {
    let resources = section.items("resourcefiles");
    for item in &resources {
        resource(client, config, env, item).await?;
    }
    let caches = section.items("caches");
    for item in &caches {
        cache(client, env, item).await?;
    }
    Ok(vec![
        (format!("{env} resource files"), resources.len()),
        (format!("{env} caches"), caches.len()),
    ])
}
