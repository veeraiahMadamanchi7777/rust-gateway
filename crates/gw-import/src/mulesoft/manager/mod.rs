//! API Manager: the JSON the Anypoint Platform API returns for one API
//! instance, in any number of files, each known by its shape:
//!
//! | Call (`.../organizations/{org}/environments/{env}/apis/{api}`) | Shape |
//! |---|---|
//! | the API itself | an object with `endpoint` |
//! | `/policies` | `{"policies": [...]}`, or the list itself |
//! | `/tiers` | `{"tiers": [...]}` |
//! | `/contracts` | `{"contracts": [...]}` |
//! | client applications (`/applications`, or one application) | `{"applications": [...]}`, or an object with `clientId` |
//!
//! The API becomes an instance like a Flex one; its policies go through
//! the same jumps; tiers, contracts and applications become API
//! products, developers, apps and keys once the proxies are known.

mod api;
mod apps;
mod policies;
mod tiers;

use super::Reading;
use serde_json::Value;

/// A document of API Manager.
pub enum Doc {
    Api(Value),
    Policies(Vec<Value>),
    Tiers(Vec<Value>),
    Contracts(Vec<Value>),
    Applications(Vec<Value>),
}

/// An id as text, whether the JSON has it as a number or a string.
pub fn id_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn list(doc: &Value, field: &str) -> Option<Vec<Value>> {
    doc.get(field)?.as_array().cloned()
}

fn is_policy(item: &Value) -> bool {
    item.get("template").is_some() || item.get("policyTemplateId").is_some()
}

/// What a document is, by its shape; `None` when it is none of these.
pub fn classify(doc: &Value) -> Option<Doc> {
    if let Value::Array(items) = doc {
        return items
            .iter()
            .all(is_policy)
            .then(|| Doc::Policies(items.clone()));
    }
    let found = if doc.get("endpoint").is_some_and(Value::is_object) {
        Doc::Api(doc.clone())
    } else if let Some(items) = list(doc, "policies") {
        Doc::Policies(items)
    } else if let Some(items) = list(doc, "tiers") {
        Doc::Tiers(items)
    } else if let Some(items) = list(doc, "contracts") {
        Doc::Contracts(items)
    } else if let Some(items) = list(doc, "applications") {
        Doc::Applications(items)
    } else if doc.get("clientId").is_some() {
        Doc::Applications(vec![doc.clone()])
    } else {
        return None;
    };
    Some(found)
}

/// The tiers, contracts and applications of the API, turned into
/// configuration once its proxies are known.
#[derive(Default)]
pub struct Plans {
    pub api: String,
    pub tiers: Vec<Value>,
    pub contracts: Vec<Value>,
    pub applications: Vec<Value>,
}

/// Read every API Manager document.
pub fn read(docs: Vec<Doc>, cx: &mut Reading) -> Result<(), String> {
    let (mut apis, mut plans, mut found) = (Vec::new(), Plans::default(), Vec::new());
    for doc in docs {
        match doc {
            Doc::Api(value) => apis.push(value),
            Doc::Policies(items) => found.extend(items),
            Doc::Tiers(items) => plans.tiers.extend(items),
            Doc::Contracts(items) => plans.contracts.extend(items),
            Doc::Applications(items) => plans.applications.extend(items),
        }
    }
    let api = match apis.as_slice() {
        [api] => api,
        [] => return Err("API Manager files without the API itself (GET .../apis/{id})".into()),
        _ => return Err("API Manager files of more than one API: import one API at a time".into()),
    };
    plans.api = api::read(api, cx)?;
    policies::read(&found, &plans.api, cx);
    cx.plans = Some(plans);
    Ok(())
}

/// Products, developers, apps and keys, once the proxies are known.
pub fn configure(cx: &mut Reading) {
    let Some(plans) = cx.plans.take() else {
        return;
    };
    let instance = cx.instances.iter().find(|i| i.name == plans.api);
    let proxies: Vec<String> = instance
        .map(|i| i.apis.iter().map(|a| a.name.clone()).collect())
        .unwrap_or_default();
    let products = tiers::products(&plans, &proxies, cx);
    apps::read(&plans, &products, &proxies, cx);
}
