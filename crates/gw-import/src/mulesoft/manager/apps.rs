//! Contracts (`GET .../apis/{id}/contracts`) and client applications to
//! developers, apps and imported keys: the application's owner is the
//! developer, the client id is the key and the client secret its secret
//! (written to `config/org/importKeys.json` only), and the app gets the
//! product of its contract's tier, or the API's own product when the
//! contract has no tier.

use super::tiers::slug;
use super::{id_text, Plans, Reading};
use crate::emit::config::Record;
use crate::report::Entry;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// The application of a contract, completed by the applications file.
fn application(contract: &Value, plans: &Plans) -> Value {
    let mut app = contract["application"].clone();
    let id = id_text(&contract["applicationId"]);
    let client = app["clientId"].clone();
    let same = |a: &&Value| {
        let by_id = !id.is_empty() && id_text(&a["id"]) == id;
        by_id || (!client.is_null() && a["clientId"] == client)
    };
    if let (Some(full), Some(map)) = (plans.applications.iter().find(same), app.as_object_mut()) {
        for (key, value) in full.as_object().into_iter().flatten() {
            map.entry(key.clone()).or_insert(value.clone());
        }
    }
    if app.is_null() {
        app = plans
            .applications
            .iter()
            .find(same)
            .cloned()
            .unwrap_or_default();
    }
    app
}

fn text<'a>(value: &'a Value, fields: &[&str]) -> Option<&'a str> {
    let found = fields
        .iter()
        .find_map(|f| value[*f].as_str().filter(|t| !t.is_empty()));
    found.or_else(|| fields.iter().find_map(|f| value["owners"][0][*f].as_str()))
}

/// The developer record of the application's owner.
fn developer(app: &Value, name: &str, notes: &mut Vec<String>) -> Value {
    let owner = text(app, &["ownerName", "owner"]).unwrap_or(name);
    let email = text(app, &["email", "ownerEmail"]).filter(|e| e.contains('@'));
    let email = email.map(str::to_string).unwrap_or_else(|| {
        notes.push(
            "the owner's e-mail is not in the export: the developer has a made-up one".into(),
        );
        format!("{}@mulesoft-import.invalid", slug(name))
    });
    let mut words = owner.split_whitespace();
    let first = text(app, &["firstName"])
        .or(words.next())
        .unwrap_or("MuleSoft");
    let rest: Vec<&str> = words.collect();
    let last = text(app, &["lastName"])
        .map(str::to_string)
        .unwrap_or(rest.join(" "));
    let last = if last.is_empty() {
        "Application".to_string()
    } else {
        last
    };
    let user = email.split('@').next().unwrap_or_default().to_string();
    json!({"email": email, "firstName": first, "lastName": last, "userName": user, "attributes": []})
}

fn one(
    contract: &Value,
    plans: &Plans,
    products: &BTreeMap<String, String>,
    cx: &mut Reading,
) -> Option<bool> {
    let app = application(contract, plans);
    let shown = app["name"].as_str().unwrap_or("an application").to_string();
    let label = format!("application `{shown}`");
    let status = contract["status"].as_str().unwrap_or("APPROVED");
    if status != "APPROVED" {
        let remark = format!("its contract is {status} in API Manager; not imported");
        cx.report.add(Entry::translated_with(label, remark));
        return None;
    }
    let Some(client_id) = app["clientId"].as_str() else {
        cx.report.add(Entry::not_translated(
            label,
            "the application has no `clientId`",
        ));
        return None;
    };
    let tier = id_text(&contract["tierId"]);
    let product = match (tier.is_empty(), products.get(&tier)) {
        (true, _) => plans.api.clone(),
        (false, Some(product)) => product.clone(),
        (false, None) => {
            let reason = format!("the SLA tier {tier} of its contract was not translated");
            cx.report.add(Entry::not_translated(label, reason));
            return None;
        }
    };
    let notes = records(&app, &shown, client_id, &product, cx);
    cx.report.add(Entry::with_notes(label, notes));
    Some(tier.is_empty())
}

/// The developer, app and key of an application with a contract; the
/// differences to report.
fn records(
    app: &Value,
    shown: &str,
    client_id: &str,
    product: &str,
    cx: &mut Reading,
) -> Vec<String> {
    let mut notes = Vec::new();
    let developer = developer(app, shown, &mut notes);
    let email = developer["email"].as_str().unwrap_or_default().to_string();
    let name = slug(shown);
    let mut key = json!({"name": name, "consumerKey": client_id, "apiProducts": [product]});
    match app["clientSecret"].as_str() {
        Some(secret) => key["consumerSecret"] = json!(secret),
        None => notes.push("the client secret is not in the export: a new one is generated".into()),
    }
    let attributes = json!([{"name": "mulesoftApplicationId", "value": id_text(&app["id"])}]);
    let record = json!({"name": name, "apiProducts": [product], "attributes": attributes});
    cx.records.extend([
        Record::Developer(developer),
        Record::App(email.clone(), record),
        Record::Key(email, key),
    ]);
    cx.report.secrets += 1;
    notes
}

/// Every contract; the API's own product when a contract has no tier.
pub fn read(
    plans: &Plans,
    products: &BTreeMap<String, String>,
    proxies: &[String],
    cx: &mut Reading,
) {
    let mut untiered = false;
    for contract in &plans.contracts {
        untiered |= one(contract, plans, products, cx).unwrap_or(false);
    }
    if untiered {
        let product = json!({"name": plans.api, "displayName": plans.api, "approvalType": "auto", "proxies": proxies});
        cx.records.push(Record::Product(product));
    }
}
