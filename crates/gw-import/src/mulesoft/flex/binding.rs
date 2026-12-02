//! Flex policies: a `PolicyBinding` resource, or an entry of an
//! `ApiInstance`'s own `policies` list. Both name the policy
//! (`policyRef`), give its `config`, and may narrow it with `order` and
//! `rules`.
//!
//! ```yaml
//! kind: PolicyBinding
//! metadata: {name: orders-cors}
//! spec:
//!   targetRef: {kind: ApiInstance, name: orders}
//!   policyRef: {kind: Extension, name: cors-flex}
//!   order: 1
//!   config: {...}
//!   rules: [{path: /admin/.*, methods: POST}]
//! ```

use super::super::policies::Raw;
use super::super::Reading;
use super::name;
use crate::fields::Fields;
use crate::report::Entry;
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// The policy's fields after `targetRef`: a raw policy, or why not.
fn policy(
    spec: &mut Fields,
    whose: String,
    instance: &str,
    custom: &BTreeSet<String>,
) -> Result<Raw, (String, String)> {
    let mut policy_ref = spec.object("policyRef").unwrap_or_default();
    policy_ref.covered(&["kind", "namespace"]);
    let policy = policy_ref.string("name").unwrap_or_default();
    let raw = Raw {
        custom: custom.contains(&policy),
        name: policy,
        whose,
        instance: instance.to_string(),
        rules: spec.value("rules"),
        config: spec.value("config").unwrap_or(json!({})),
        order: spec.int("order").unwrap_or(0),
    };
    let unread = spec.unread().into_iter().chain(policy_ref.unread()).next();
    if let Some(field) = unread {
        let reason = format!("`{field}` on the policy is not translated");
        return Err((raw.label(), reason));
    }
    Ok(raw)
}

fn add(found: Result<Raw, (String, String)>, cx: &mut Reading) {
    match found {
        Ok(raw) => cx.policies.push(raw),
        Err((label, reason)) => cx.report.add(Entry::not_translated(label, reason)),
    }
}

/// A `PolicyBinding` resource.
pub fn read(doc: &Value, custom: &BTreeSet<String>, cx: &mut Reading) {
    let mut spec = Fields::new(&doc["spec"]);
    let whose = format!("binding `{}`", name(doc));
    let mut target = spec.object("targetRef").unwrap_or_default();
    target.covered(&["namespace"]);
    let kind = target.string("kind").unwrap_or("ApiInstance".into());
    let instance = target.string("name").unwrap_or_default();
    let reason = match kind.as_str() {
        "ApiInstance" if cx.has_instance(&instance) => None,
        "ApiInstance" => Some(format!(
            "the API instance `{instance}` it names is not in the export"
        )),
        "Service" => Some("a policy on a Service (an outbound policy) is not translated".into()),
        other => Some(format!("a binding to a `{other}` is not translated")),
    };
    let found = policy(&mut spec, whose, &instance, custom);
    let found = match (reason, found) {
        (Some(reason), Ok(raw)) => Err((raw.label(), reason)),
        (_, found) => found,
    };
    add(found, cx);
}

/// The entries of an `ApiInstance`'s own `policies` list.
pub fn inline(list: &[Value], instance: &str, custom: &BTreeSet<String>, cx: &mut Reading) {
    for value in list {
        let mut spec = Fields::new(value);
        let whose = format!("API instance `{instance}`");
        add(policy(&mut spec, whose, instance, custom), cx);
    }
}
