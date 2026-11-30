//! `org/`: API products, developers, their apps and imported keys.

use super::{files, items, name_of, upsert};
use crate::client::{ok, MgmtClient};
use reqwest::Method;
use serde_json::{json, Value};
use std::path::Path;

async fn apps(client: &MgmtClient, dir: &Path) -> Result<usize, String> {
    let mut count = 0;
    for file in files(dir, "developerApps")? {
        for (email, apps) in file.as_object().into_iter().flatten() {
            for app in apps.as_array().into_iter().flatten() {
                let collection = format!("/developers/{email}/apps");
                upsert(client, &collection, &name_of(app, "name")?, app).await?;
                count += 1;
            }
        }
    }
    Ok(count)
}

async fn key(client: &MgmtClient, keys: &str, key: &Value) -> Result<(), String> {
    let consumer_key = name_of(key, "consumerKey")?;
    let body = json!({"consumerKey": consumer_key, "consumerSecret": key["consumerSecret"], "expiresInSeconds": key["expiresInSeconds"]});
    let created = client.call(Method::POST, keys, Some(&body)).await?;
    if created.0 != 409 {
        ok(&format!("import key {consumer_key}"), created)?;
    }
    let products =
        json!({"apiProducts": key["apiProducts"].as_array().cloned().unwrap_or_default()});
    let at = format!("{keys}/{consumer_key}");
    ok(
        &format!("products of key {consumer_key}"),
        client.call(Method::POST, &at, Some(&products)).await?,
    )
    .map(|_| ())
}

/// `importKeys.json`: `{email: {app: [key]}}` (shape assumed; see STATUS.md).
async fn keys(client: &MgmtClient, dir: &Path) -> Result<usize, String> {
    let mut count = 0;
    for file in files(dir, "importKeys")? {
        for (email, apps) in file.as_object().into_iter().flatten() {
            for (app, keys) in apps.as_object().into_iter().flatten() {
                let collection = format!("/developers/{email}/apps/{app}/keys");
                for item in keys.as_array().into_iter().flatten() {
                    key(client, &collection, item).await?;
                    count += 1;
                }
            }
        }
    }
    Ok(count)
}

pub async fn apply(client: &MgmtClient, dir: &Path) -> Result<Vec<(String, usize)>, String> {
    let products = items(dir, "apiProducts")?;
    for product in &products {
        upsert(client, "/apiproducts", &name_of(product, "name")?, product).await?;
    }
    let developers = items(dir, "developers")?;
    for developer in &developers {
        upsert(
            client,
            "/developers",
            &name_of(developer, "email")?,
            developer,
        )
        .await?;
    }
    Ok(vec![
        ("api products".into(), products.len()),
        ("developers".into(), developers.len()),
        ("developer apps".into(), apps(client, dir).await?),
        ("imported keys".into(), keys(client, dir).await?),
    ])
}
