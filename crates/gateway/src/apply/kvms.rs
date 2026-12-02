//! `kvms` at any scope: create each map, then write its entries. With
//! `create`, a map that exists is left as it is, entries and all.

use super::Writer;
use super::{name_of, Section};
use crate::client::ok;
use reqwest::Method;
use serde_json::{json, Value};

async fn entry(client: &Writer<'_>, entries: &str, item: &Value) -> Result<(), String> {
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
pub async fn apply(client: &Writer<'_>, section: &Section, prefix: &str) -> Result<usize, String> {
    let maps = section.items("kvms");
    for map in &maps {
        let name = name_of(map, "name")?;
        let created = client
            .call(
                Method::POST,
                prefix,
                Some(&json!({"name": name, "encrypted": true})),
            )
            .await?;
        if created.0 == 409 && !client.replace {
            continue;
        }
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
