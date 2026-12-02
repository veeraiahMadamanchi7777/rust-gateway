//! Usage plans (`get-usage-plans`): one API product each, for the APIs
//! of the import its stages name, with the plan's quota and its throttle
//! rate as an attribute the API key jump's SpikeArrest reads. Usage plan
//! keys (`get-usage-plan-keys`) say which keys are in a plan.

use super::files::items;
use super::{clean, Reading};
use crate::emit::config::Record;
use crate::fields::Fields;
use crate::report::Entry;
use serde_json::{json, Value};

/// The product attribute that holds a plan's throttle rate.
pub const RATE: &str = "aws-throttle-rate";

/// One usage plan as the reader found it.
#[derive(Debug, Clone, Default)]
pub(crate) struct PlanSeen {
    pub id: String,
    pub product: String,
    /// The proxies of the import the plan's stages name.
    pub proxies: Vec<String>,
    pub quota: bool,
    pub throttle: bool,
    /// The ids of its keys.
    pub keys: Vec<String>,
}

/// `{limit, offset, period}` to the product's quota fields.
fn quota(fields: &mut Fields, product: &mut Value, notes: &mut Vec<String>) -> bool {
    let Some(mut quota) = fields.object("quota") else {
        return false;
    };
    let limit = quota.int("limit").unwrap_or_default();
    let (interval, unit) = match quota.string("period").as_deref() {
        Some("WEEK") => ("7", "day"),
        Some("MONTH") => ("1", "month"),
        _ => ("1", "day"),
    };
    if interval == "7" {
        notes.push("the weekly quota counts 7 days from the first call, not AWS's week".into());
    }
    if quota.int("offset").unwrap_or_default() != 0 {
        notes.push("the quota `offset` was not translated: the period starts on time".into());
    }
    product["quota"] = json!(limit.to_string());
    product["quotaInterval"] = json!(interval);
    product["quotaTimeUnit"] = json!(unit);
    product["quotaCounterScope"] = json!("PRODUCT");
    true
}

/// `{rateLimit, burstLimit}` to the rate attribute: per second, or per
/// minute when it is below one per second.
fn throttle(fields: &mut Fields, product: &mut Value, notes: &mut Vec<String>) -> bool {
    let Some(found) = fields.value("throttle") else {
        return false;
    };
    let rate = found["rateLimit"].as_f64().unwrap_or_default();
    let text = match rate >= 1.0 {
        true => format!("{}ps", rate.round() as i64),
        false => format!("{}pm", (rate * 60.0).round().max(1.0) as i64),
    };
    let attribute = json!([{"name": RATE, "value": text}]);
    product["attributes"] = attribute;
    if let Some(burst) = found["burstLimit"].as_i64() {
        notes.push(format!(
            "`burstLimit` {burst} is approximated: SpikeArrest smooths calls to the rate \
             ({text}) and has no burst bucket"
        ));
    }
    true
}

/// The proxies of the plan's stages that the import has.
fn proxies(fields: &mut Fields, cx: &Reading, notes: &mut Vec<String>) -> Vec<String> {
    let stages = fields.value("apiStages").unwrap_or_default();
    let mut found = Vec::new();
    for stage in stages.as_array().into_iter().flatten() {
        let id = stage["apiId"].as_str().unwrap_or_default();
        let api = cx.apis.iter().find(|a| a.id.as_deref() == Some(id));
        match api {
            Some(api) => found.push(api.name.clone()),
            None => notes.push(format!("its API `{id}` is not in the import")),
        }
        if stage.get("throttle").is_some_and(|t| t != &json!({})) {
            notes.push(format!(
                "the per-method throttles of `{id}` were not translated"
            ));
        }
    }
    found
}

fn plan(item: &Value, cx: &mut Reading) {
    let mut fields = Fields::new(item);
    fields.covered(&["id", "description", "tags", "productCode"]);
    let id = fields.string("id").unwrap_or_default();
    let name = fields.string("name").unwrap_or(id.clone());
    let product_name = clean(&name);
    let mut notes = Vec::new();
    let mut product = json!({"name": product_name, "displayName": name, "approvalType": "auto"});
    let proxies = proxies(&mut fields, cx, &mut notes);
    product["proxies"] = json!(proxies);
    let quota = quota(&mut fields, &mut product, &mut notes);
    let throttle = throttle(&mut fields, &mut product, &mut notes);
    notes.extend(fields.unread_notes());
    cx.report
        .add(Entry::with_notes(format!("usage plan `{name}`"), notes));
    cx.export.records.push(Record::Product(product));
    let plan = PlanSeen {
        id,
        product: product_name,
        proxies,
        quota,
        throttle,
        keys: Vec::new(),
    };
    cx.plans.push(plan);
}

/// The usage plans of one `get-usage-plans` output.
pub fn read(doc: &Value, cx: &mut Reading) {
    for item in items(doc) {
        plan(&item, cx);
    }
}

/// The keys of one `get-usage-plan-keys` output: the plan is the one
/// its file name names (by id or name), or the only one.
pub fn read_keys(file: &str, doc: &Value, cx: &mut Reading) {
    let named = |p: &PlanSeen| file.contains(&p.id) || file.contains(&p.product);
    let found: Vec<usize> = (0..cx.plans.len())
        .filter(|i| named(&cx.plans[*i]))
        .collect();
    let index = match (found.as_slice(), cx.plans.len()) {
        ([one], _) => *one,
        (_, 1) => 0,
        _ => {
            let reason = "its file name names no usage plan of the import (by id or name)";
            let label = format!("file `{file}`");
            return cx.report.add(Entry::not_translated(label, reason));
        }
    };
    let ids = items(doc)
        .into_iter()
        .filter_map(|k| Some(k["id"].as_str()?.to_string()));
    cx.plans[index].keys.extend(ids);
}
