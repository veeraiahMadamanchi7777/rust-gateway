//! Flex Gateway in local mode: YAML resources of `apiVersion:
//! gateway.mulesoft.com/v1alpha1`. `Service` resources are read first,
//! then the `ApiInstance`s that use them, then the `PolicyBinding`s that
//! name those. `Extension` resources define custom policies.

mod api_instance;
mod binding;
mod route;

use super::Reading;
use crate::fields::Fields;
use crate::report::Entry;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const VERSION: &str = "gateway.mulesoft.com/v1alpha1";

pub fn is_flex(doc: &Value) -> bool {
    let version = doc["apiVersion"].as_str().unwrap_or_default();
    version.starts_with("gateway.mulesoft.com/")
}

fn kind(doc: &Value) -> &str {
    doc["kind"].as_str().unwrap_or("a resource")
}

pub(crate) fn name(doc: &Value) -> String {
    doc["metadata"]["name"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// The `Service` resources: their address by name, and an entry each.
fn services(docs: &[&Value], cx: &mut Reading) -> BTreeMap<String, (String, Entry)> {
    let mut found = BTreeMap::new();
    for doc in docs.iter().filter(|d| kind(d) == "Service") {
        let mut fields = Fields::new(doc);
        fields.covered(&["apiVersion", "kind", "metadata"]);
        let label = format!("Service `{}`", name(doc));
        let mut spec = fields.object("spec").unwrap_or_default();
        let Some(address) = spec.string("address") else {
            cx.report
                .add(Entry::not_translated(label, "it has no `address`"));
            continue;
        };
        let mut notes = spec.unread_notes();
        notes.extend(fields.unread_notes());
        found.insert(name(doc), (address, Entry::with_notes(label, notes)));
    }
    found
}

fn report_services(
    services: BTreeMap<String, (String, Entry)>,
    used: &BTreeSet<String>,
    cx: &mut Reading,
) {
    for (name, (_, entry)) in services {
        let entry = match used.contains(&name) {
            true => entry,
            false => {
                Entry::translated_with(entry.object, "no API instance uses it; nothing was written")
            }
        };
        cx.report.add(entry);
    }
}

fn other(doc: &Value, cx: &mut Reading) {
    let label = format!("{} `{}`", kind(doc), name(doc));
    let entry = match kind(doc) {
        "Configuration" => Entry::with_notes(
            label,
            vec!["gateway settings (logging, shared storage): the gateway's own configuration replaces them".into()],
        ),
        "Extension" => Entry::translated_with(label, "defines a custom policy; its bindings are reported"),
        other => Entry::not_translated(label, format!("the kind `{other}` is not translated")),
    };
    cx.report.add(entry);
}

/// Read every Flex document.
pub fn read(docs: &[&Value], cx: &mut Reading) {
    let (known, odd): (Vec<&Value>, Vec<&Value>) = docs
        .iter()
        .partition(|d| d["apiVersion"].as_str() == Some(VERSION));
    for doc in odd {
        let label = format!("{} `{}`", kind(doc), name(doc));
        let reason = format!("only apiVersion {VERSION} is read");
        cx.report.add(Entry::not_translated(label, reason));
    }
    let services = services(&known, cx);
    let addresses = services
        .iter()
        .map(|(n, (a, _))| (n.clone(), a.clone()))
        .collect();
    let mut used = BTreeSet::new();
    let custom: BTreeSet<String> = known
        .iter()
        .filter(|d| kind(d) == "Extension")
        .map(|d| name(d))
        .collect();
    for doc in known.iter().filter(|d| kind(d) == "ApiInstance") {
        api_instance::read(doc, &addresses, &mut used, &custom, cx);
    }
    let bindings = known.iter().filter(|d| kind(d) == "PolicyBinding");
    let (routes, bindings): (Vec<_>, Vec<_>) = bindings.partition(|d| route::is_route(d));
    let mut found = route::Services {
        addresses: &addresses,
        used: &mut used,
    };
    for doc in routes {
        route::read(doc, &mut found, cx);
    }
    cx.instances.iter_mut().for_each(super::timeout::default);
    report_services(services, &used, cx);
    for doc in bindings {
        binding::read(doc, &custom, cx);
    }
    let rest = ["Service", "ApiInstance", "PolicyBinding"];
    for doc in known.iter().filter(|d| !rest.contains(&kind(d))) {
        other(doc, cx);
    }
}

/// What a configuration without an `ApiInstance` holds, and what it
/// needs: `: it has 1 PolicyBinding and 1 Service, for the API instance
/// `x`; import it with the file that defines ...`. Empty when it holds
/// neither.
pub fn fragments(docs: &[&Value]) -> String {
    let count = |k: &str| docs.iter().filter(|d| kind(d) == k).count();
    let (bindings, services) = (count("PolicyBinding"), count("Service"));
    if bindings + services == 0 {
        return String::new();
    }
    let targets: BTreeSet<String> = docs
        .iter()
        .filter(|d| kind(d) == "PolicyBinding")
        .filter_map(|d| d["spec"]["targetRef"]["name"].as_str())
        .map(|n| format!("`{n}`"))
        .collect();
    let named = match targets.is_empty() {
        true => String::new(),
        false => format!(
            ", for the API instance {}",
            Vec::from_iter(targets).join(", ")
        ),
    };
    format!(
        ": it has {bindings} PolicyBinding and {services} Service{named}; import it with \
         the file that defines the API instance (`import mulesoft <directory>` reads every \
         file of the directory)"
    )
}
