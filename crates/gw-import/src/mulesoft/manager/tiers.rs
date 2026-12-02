//! SLA tiers (`GET .../apis/{id}/tiers`) to API products: one per tier,
//! for every proxy of the API, with the tier's first limit as the
//! product's quota (which `rate-limiting-sla-based` enforces).

use super::super::jumps::quota;
use super::super::Reading;
use super::Plans;
use crate::emit::config::Record;
use crate::fields::Fields;
use crate::report::Entry;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub fn slug(text: &str) -> String {
    let keep = |c: char| {
        if c.is_ascii_alphanumeric() {
            c.to_ascii_lowercase()
        } else {
            '-'
        }
    };
    text.chars().map(keep).collect()
}

/// The quota fields of the first limit.
fn limit(fields: &mut Fields, notes: &mut Vec<String>) -> Result<Option<Value>, String> {
    let limits = fields
        .value("limits")
        .and_then(|l| l.as_array().cloned())
        .unwrap_or_default();
    let Some(first) = limits.first() else {
        notes.push("the tier has no limit: the product has no quota".into());
        return Ok(None);
    };
    if limits.len() > 1 {
        notes.push("only the tier's first limit is the product's quota".into());
    }
    let count = first["maximumRequests"]
        .as_i64()
        .ok_or("a limit has no `maximumRequests`")?;
    let millis = first["timePeriodInMilliseconds"]
        .as_i64()
        .unwrap_or_default();
    let (interval, unit) = quota::window(millis).map_err(|skip| skip.0)?;
    let fields = json!({"quota": count.to_string(), "quotaInterval": interval.to_string(), "quotaTimeUnit": unit});
    Ok(Some(fields))
}

fn product(
    tier: &Value,
    api: &str,
    proxies: &[String],
    notes: &mut Vec<String>,
) -> Result<(String, Value), String> {
    let mut fields = Fields::new(tier);
    fields.covered(&[
        "audit",
        "apiId",
        "visible",
        "masterOrganizationId",
        "organizationId",
        "applicationCount",
    ]);
    let id = fields
        .value("id")
        .map(|v| super::id_text(&v))
        .unwrap_or_default();
    let name = fields.string("name").unwrap_or(id.clone());
    let status = fields.string("status").unwrap_or("ACTIVE".into());
    if status != "ACTIVE" {
        notes.push(format!("the tier is {status} in API Manager"));
    }
    if fields.bool("autoApprove") == Some(false) {
        notes.push("new contracts need approval in MuleSoft; the product approves keys automatically so the imported contracts keep working: set `approvalType` to manual after `apply` if wanted".into());
    }
    let mut product = json!({
        "name": format!("{api}-{}", slug(&name)),
        "displayName": format!("{api} {name}"),
        "description": fields.string("description").unwrap_or_default(),
        "approvalType": "auto",
        "proxies": proxies,
    });
    if let Some(Value::Object(quota)) = limit(&mut fields, notes)? {
        product.as_object_mut().expect("an object").extend(quota);
    }
    notes.extend(fields.unread_notes());
    Ok((id, product))
}

/// Every tier as a product; the product name of each tier, by tier id.
pub fn products(plans: &Plans, proxies: &[String], cx: &mut Reading) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for tier in &plans.tiers {
        let label = format!("SLA tier `{}`", tier["name"].as_str().unwrap_or_default());
        let mut notes = Vec::new();
        match product(tier, &plans.api, proxies, &mut notes) {
            Ok((id, product)) => {
                found.insert(id, product["name"].as_str().unwrap_or_default().to_string());
                cx.records.push(Record::Product(product));
                cx.report.add(Entry::with_notes(label, notes));
            }
            Err(reason) => cx.report.add(Entry::not_translated(label, reason)),
        }
    }
    found
}
