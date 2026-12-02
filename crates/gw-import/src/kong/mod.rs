//! The Kong kit: a decK declarative file (`deck gateway dump`, format
//! 3.0; 1.1 and 2.1 read the same way), YAML or JSON, to the neutral
//! model. One file per kind of Kong entity; the plugin translations are
//! the jumps in `jumps/`.

mod consumers;
mod credentials;
mod entities;
pub mod jumps;
mod meta;
mod plugins;
mod routes;
mod service_target;
mod services;
mod upstreams;
mod url;

use crate::fields::Fields;
use crate::model::{Export, Scope};
use crate::report::{Entry, Report};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// What the reader has found so far.
#[derive(Default)]
pub(crate) struct Reading {
    pub export: Export,
    pub report: Report,
    pub upstreams: BTreeMap<String, upstreams::Upstream>,
    pub used_upstreams: BTreeSet<String>,
    /// Plugins as declared, with the scope their place gives them.
    pub raw_plugins: Vec<(Value, Scope, Option<String>)>,
    /// Route names and ids to their scope, for top-level plugins.
    pub route_refs: BTreeMap<String, Scope>,
    /// Service ids to names.
    pub service_refs: BTreeMap<String, String>,
    /// Consumer names and ids to names.
    pub consumer_refs: BTreeMap<String, String>,
    /// `_plugin_configs`: configurations plugins name with `_config`.
    pub plugin_configs: serde_json::Map<String, Value>,
}

impl Reading {
    pub fn plugins_of(&mut self, values: &[Value], scope: Scope) {
        let found = values.iter().map(|v| (v.clone(), scope.clone(), None));
        self.raw_plugins.extend(found);
    }
}

/// The key value map of the consumers' groups: app name to its groups as
/// Kong sends them in X-Consumer-Groups (`admin, anon`).
pub const ACL_GROUPS: &str = "kong-acl-groups";

/// A Kong name that can name an API proxy.
pub(crate) fn valid_name(name: &str) -> bool {
    let fine = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    !name.is_empty() && name.chars().all(fine)
}

/// `orders`, `{name: orders}` or `{id: ...}`: the text of a reference.
pub(crate) fn reference(value: &Value) -> Option<String> {
    let text = match value {
        Value::Object(map) => map.get("name").or_else(|| map.get("id"))?.as_str(),
        other => other.as_str(),
    };
    text.map(str::to_string)
}

fn list(fields: &mut Fields, name: &str) -> Vec<Value> {
    let value = fields.value(name).unwrap_or_default();
    value.as_array().cloned().unwrap_or_default()
}

fn format(fields: &mut Fields) -> Result<(), String> {
    let version = fields.value("_format_version").unwrap_or_default();
    let version = version
        .as_str()
        .map(str::to_string)
        .unwrap_or(version.to_string());
    match version.as_str() {
        "3.0" | "2.1" | "1.1" => Ok(()),
        "null" => Err("not a decK file: there is no `_format_version`".into()),
        other => Err(format!(
            "decK format `{other}` is not read (3.0, 2.1, 1.1 are)"
        )),
    }
}

fn read_upstreams(fields: &mut Fields, cx: &mut Reading) {
    for value in list(fields, "upstreams") {
        match upstreams::read(&value) {
            Ok((name, upstream)) => {
                cx.upstreams.insert(name, upstream);
            }
            Err(entry) => cx.report.add(entry),
        }
    }
}

fn report_upstreams(cx: &mut Reading) {
    for (name, upstream) in &cx.upstreams {
        let label = format!("upstream `{name}`");
        let entry = match cx.used_upstreams.contains(name) {
            true => Entry::with_notes(label, upstream.notes.clone()),
            false => Entry::translated_with(label, "no service uses it; nothing was written"),
        };
        cx.report.add(entry);
    }
}

/// The export and the report entries of what was read.
pub fn read(doc: &Value) -> Result<(Export, Report), String> {
    let mut fields = Fields::new(doc);
    format(&mut fields)?;
    let mut cx = Reading::default();
    meta::root(&mut fields, &mut cx);
    read_upstreams(&mut fields, &mut cx);
    let services = list(&mut fields, "services");
    let routes = list(&mut fields, "routes");
    entities::services(&services, routes, &mut cx);
    report_upstreams(&mut cx);
    consumers::read_all(&mut fields, &mut cx);
    let top = list(&mut fields, "plugins");
    entities::top_level_plugins(&top, &mut cx);
    entities::plugins(&mut cx);
    for name in fields.unread() {
        let reason = "this kit does not translate these Kong entities";
        cx.report
            .add(Entry::not_translated(format!("`{name}`"), reason));
    }
    Ok((cx.export, cx.report))
}
