//! `kvms.json` at any scope: create each map, then write its entries.

use super::{items, name_of};
use crate::client::{ok, MgmtClient};
use reqwest::Method;
use serde_json::{json, Value};
use std::path::Path;

async fn entry(client: &MgmtClient, entries: &str, item: &Value) -> Result<(), String> {
    let name = name_of(item, "name")?;
    let body = json!({"name": name, "value": item["value"].as_str().unwrap_or_default()});
    let created = client.call(Method::POST, entries, Some(&body)).await?;
    if created.0 == 409 {
        let replaced = client
            .call(Method::PUT, &format!("{entries}/{name}"), Some(&body))
            .await?;
        return ok(&format!("update entry {name}"), replaced).map(|_| ());
    }
    ok(&format!("create entry {name}"), created).map(|_| ())
}

/// Returns how many maps were written.
pub async fn apply(client: &MgmtClient, dir: &Path, prefix: &str) -> Result<usize, String> {
    let maps = items(dir, "kvms")?;
    for map in &maps {
        let name = name_of(map, "name")?;
        let created = client
            .call(
                Method::POST,
                prefix,
                Some(&json!({"name": name, "encrypted": true})),
            )
            .await?;
        if created.0 != 409 {
            ok(&format!("create map {name}"), created)?;
        }
        let entries = format!("{prefix}/{name}/entries");
        for item in map["entry"].as_array().into_iter().flatten() {
            entry(client, &entries, item).await?;
        }
    }
    Ok(maps.len())
}

/// `api/<proxy>/kvms.json` for every proxy directory.
pub async fn apply_proxies(
    client: &MgmtClient,
    dir: &Path,
) -> Result<Vec<(String, usize)>, String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(Vec::new());
    };
    let mut counts = Vec::new();
    for path in entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
    {
        let proxy = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let prefix = format!("/apis/{proxy}/keyvaluemaps");
        counts.push((
            format!("{proxy} kvms"),
            apply(client, &path, &prefix).await?,
        ));
    }
    Ok(counts)
}
