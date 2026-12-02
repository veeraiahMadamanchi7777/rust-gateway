//! The organization: API products, developers, their apps and imported
//! keys, AppGroups, their apps and imported keys.

use super::Writer;
use super::{name_of, upsert, Counts, Section};
use crate::client::ok;
use reqwest::Method;
use serde_json::{json, Value};

/// Apps grouped under their owner: `{ "<owner>": [app] }`.
pub(crate) async fn owned_apps(
    client: &Writer<'_>,
    section: &Section,
    kind: &str,
    owners: &str,
) -> Result<usize, String> {
    let mut count = 0;
    for file in section.files(kind) {
        for (owner, apps) in file.as_object().into_iter().flatten() {
            for app in apps.as_array().into_iter().flatten() {
                let collection = format!("/{owners}/{owner}/apps");
                upsert(client, &collection, &name_of(app, "name")?, app).await?;
                count += 1;
            }
        }
    }
    Ok(count)
}

/// Create a key with the given value, then give it its API products.
async fn key(client: &Writer<'_>, keys: &str, key: &Value) -> Result<(), String> {
    let consumer_key = name_of(key, "consumerKey")?;
    let mut body = json!({"consumerKey": consumer_key, "consumerSecret": key["consumerSecret"]});
    if !key["expiresInSeconds"].is_null() {
        body["expiresInSeconds"] = key["expiresInSeconds"].clone();
    }
    let created = client.call(Method::POST, keys, Some(&body)).await?;
    if created.0 == 409 && !client.replace {
        return Ok(());
    }
    if created.0 != 409 {
        ok(&format!("import key {consumer_key}"), created)?;
    }
    let products = key["apiProducts"].as_array().cloned().unwrap_or_default();
    let products = json!({ "apiProducts": products });
    let at = format!("{keys}/{consumer_key}");
    let added = client.call(Method::POST, &at, Some(&products)).await?;
    ok(&format!("products of key {consumer_key}"), added).map(|_| ())
}

/// The keys of one owner, as `(app, key)` pairs. The plugin's sample is
/// a list of keys that each name their app; the object form (app name
/// to its keys) that this gateway read before it had the sample is
/// still accepted.
fn keys_of(owned: &Value) -> Result<Vec<(String, Value)>, String> {
    let mut found = Vec::new();
    for key in owned.as_array().into_iter().flatten() {
        found.push((name_of(key, "name")?, key.clone()));
    }
    for (app, keys) in owned.as_object().into_iter().flatten() {
        let keys = keys.as_array().into_iter().flatten();
        found.extend(keys.map(|key| (app.clone(), key.clone())));
    }
    Ok(found)
}

/// Imported keys grouped under their owner (`importKeys`,
/// `importAppGroupAppKeys`).
pub(crate) async fn owned_keys(
    client: &Writer<'_>,
    section: &Section,
    kind: &str,
    owners: &str,
) -> Result<usize, String> {
    let mut count = 0;
    for file in section.files(kind) {
        for (owner, owned) in file.as_object().into_iter().flatten() {
            for (app, item) in keys_of(owned)? {
                let collection = format!("/{owners}/{owner}/apps/{app}/keys");
                key(client, &collection, &item).await?;
                count += 1;
            }
        }
    }
    Ok(count)
}

pub async fn apply(client: &Writer<'_>, section: &Section) -> Result<Counts, String> {
    let products = section.items("apiProducts");
    for product in &products {
        upsert(client, "/apiproducts", &name_of(product, "name")?, product).await?;
    }
    let developers = section.items("developers");
    for developer in &developers {
        let email = name_of(developer, "email")?;
        upsert(client, "/developers", &email, developer).await?;
    }
    let apps = owned_apps(client, section, "developerApps", "developers").await?;
    let keys = owned_keys(client, section, "importKeys", "developers").await?;
    let groups = section.items("appGroups");
    for group in &groups {
        upsert(client, "/appgroups", &name_of(group, "name")?, group).await?;
    }
    let group_apps = owned_apps(client, section, "appGroupApps", "appgroups").await?;
    let group_keys = owned_keys(client, section, "importAppGroupAppKeys", "appgroups").await?;
    Ok(vec![
        ("api products".into(), products.len()),
        ("developers".into(), developers.len()),
        ("developer apps".into(), apps),
        ("imported keys".into(), keys),
        ("AppGroups".into(), groups.len()),
        ("AppGroup apps".into(), group_apps),
        ("imported AppGroup keys".into(), group_keys),
    ])
}
