//! Consumers to the identity records Apigee keeps: one API product per
//! API, and per consumer a developer, an app with every product, and its
//! keys imported with their values. Secrets: `importKeys.json` only.

use super::config::{Config, Record};
use crate::model::Export;
use serde_json::{json, Value};

/// The made-up address of a consumer's developer; `.invalid` is a
/// reserved domain, so it can never reach anyone.
pub fn developer_email(consumer: &str) -> String {
    format!("{consumer}@consumers.invalid")
}

fn product(api: &str, env: &str) -> Value {
    json!({
        "name": api,
        "displayName": api,
        "approvalType": "auto",
        "environments": [env],
        "proxies": [api],
        "apiResources": ["/**"],
    })
}

/// A consumer secret: Apigee wants one with every imported key; the
/// source's keys have none, so it is random.
fn secret() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

/// Write the identity records; returns how many keys were imported.
pub fn emit(export: &Export, env: &str, config: &mut Config) -> usize {
    if export.consumers.is_empty() {
        return 0;
    }
    let products: Vec<String> = export.apis.iter().map(|a| a.name.clone()).collect();
    for api in &products {
        config.add(Record::Product(product(api, env)));
    }
    let mut keys = 0;
    for consumer in &export.consumers {
        let email = developer_email(&consumer.name);
        config.developers.push(json!({
            "email": email, "firstName": consumer.name, "lastName": "(imported)",
            "userName": consumer.name, "attributes": [],
        }));
        let app = json!({"name": consumer.name, "apiProducts": products});
        config.apps.entry(email.clone()).or_default().push(app);
        let imported = consumer.keys.iter().map(|key| {
            json!({"name": consumer.name, "consumerKey": key,
                   "consumerSecret": secret(), "apiProducts": products})
        });
        let owned = config.keys.entry(email).or_default();
        owned.extend(imported);
        keys += consumer.keys.len();
    }
    keys
}
