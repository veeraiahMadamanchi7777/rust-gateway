//! API Manager policies (`GET .../apis/{id}/policies`) to the same raw
//! policies as Flex's. The policy is named by its template's asset id;
//! a template outside MuleSoft's group is a custom policy. A resource
//! level policy's `pointcutData` becomes Flex-style rules. Where API
//! Manager writes a list of strings as a list of `{"value": ...}` objects,
//! the reader turns it back into strings, so the jumps read one shape.

use super::super::policies::Raw;
use super::super::Reading;
use crate::fields::Fields;
use crate::report::Entry;
use serde_json::{json, Map, Value};

/// The Exchange group of MuleSoft's own policies.
const MULESOFT: &str = "68ef9520-24e9-4cf2-b2f5-620025690913";

/// `[{"value": "a"}, {"value": "b"}]` becomes `["a", "b"]`, at any depth.
fn normalized(value: Value) -> Value {
    let single = |item: &Value| {
        item.as_object()
            .filter(|o| o.len() == 1)?
            .get("value")
            .cloned()
    };
    match value {
        Value::Array(items) if !items.is_empty() && items.iter().all(|i| single(i).is_some()) => {
            Value::Array(items.iter().filter_map(single).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(normalized).collect()),
        Value::Object(map) => {
            let map: Map<String, Value> =
                map.into_iter().map(|(k, v)| (k, normalized(v))).collect();
            Value::Object(map)
        }
        other => other,
    }
}

/// `pointcutData` as rules: `methodRegex` and `uriTemplateRegex`.
fn rules(pointcuts: Option<Value>) -> Option<Value> {
    let list = pointcuts?.as_array()?.clone();
    let rule = |p: &Value| {
        let mut rule = json!({});
        if let Some(methods) = p["methodRegex"].as_str() {
            rule["methods"] = json!(methods);
        }
        if let Some(path) = p["uriTemplateRegex"].as_str() {
            rule["path"] = json!(path);
        }
        rule
    };
    Some(Value::Array(list.iter().map(rule).collect()))
}

fn one(value: &Value, api: &str, cx: &mut Reading) {
    let mut fields = Fields::new(value);
    fields.covered(&[
        "id",
        "policyTemplateId",
        "apiId",
        "audit",
        "masterOrganizationId",
        "organizationId",
        "version",
    ]);
    let mut template = fields.object("template").unwrap_or_default();
    let group = template.string("groupId").unwrap_or(MULESOFT.into());
    let name = template.string("assetId").unwrap_or_default();
    let raw = Raw {
        custom: group != MULESOFT,
        name,
        whose: format!("API `{api}`"),
        instance: api.to_string(),
        rules: rules(fields.value("pointcutData")),
        config: normalized(fields.value("configurationData").unwrap_or(json!({}))),
        order: fields.int("order").unwrap_or(0),
    };
    if fields.bool("disabled") == Some(true) {
        let remark = "disabled in API Manager; nothing was written";
        return cx.report.add(Entry::translated_with(raw.label(), remark));
    }
    template.covered(&["assetVersion"]);
    let unread = fields.unread().into_iter().chain(template.unread()).next();
    match unread {
        Some(field) => {
            let reason = format!("`{field}` on the policy is not translated");
            cx.report.add(Entry::not_translated(raw.label(), reason));
        }
        None => cx.policies.push(raw),
    }
}

/// Every policy of the API.
pub fn read(list: &[Value], api: &str, cx: &mut Reading) {
    for value in list {
        one(value, api, cx);
    }
}
