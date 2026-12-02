//! The keys of the declarative format that are not Kong entities
//! (Kong/developer.konghq.com: `app/deck/dbless-vs-deck.md`,
//! `app/deck/gateway/deduplicate.md`): comments Kong ignores, file-level
//! metadata, and plugin configurations shared through `_plugin_configs`.

use super::Reading;
use crate::fields::Fields;
use crate::report::Entry;
use serde_json::{Map, Value};

/// Opaque data Kong ignores, on any entity and on the root object.
const IGNORED: [&str; 2] = ["_comment", "_ignore"];

/// The fields of one Kong entity, its comments already set aside.
pub fn entity(value: &Value) -> Fields {
    let mut fields = Fields::new(value);
    fields.covered(&IGNORED);
    fields
}

/// The root object's own keys: metadata that changes nothing on the
/// gateway (`_workspace`, `_konnect`, `_transform`, `_info.select_tags`),
/// `_info.defaults`, which decK applies to the entities, and the shared
/// plugin configurations.
pub fn root(fields: &mut Fields, cx: &mut Reading) {
    fields.covered(&IGNORED);
    fields.covered(&["_workspace", "_transform", "_konnect"]);
    let info = fields.value("_info").unwrap_or_default();
    let defaults = info.get("defaults").and_then(Value::as_object);
    if defaults.is_some_and(|d| !d.is_empty()) {
        let reason = "decK applies these values to the entities that leave them out; they \
                      were not applied: set them on the entities";
        cx.report
            .add(Entry::not_translated("`_info.defaults`", reason));
    }
    let shared = fields.value("_plugin_configs").unwrap_or_default();
    cx.plugin_configs = shared.as_object().cloned().unwrap_or_default();
    if fields.value("partials").is_some() {
        let remark = "settings shared by the plugins that link them; each such plugin is \
                      reported with them";
        cx.report.add(Entry::translated_with("`partials`", remark));
    }
}

/// A plugin with the shared configuration its `_config` names merged
/// under its own `config` ("Specific values set for entities take
/// precedence over values defined in `_plugin_configs`").
pub fn shared(plugin: &Value, configs: &Map<String, Value>) -> Result<Value, String> {
    let Some(name) = plugin.get("_config").and_then(Value::as_str) else {
        return Ok(plugin.clone());
    };
    let base = configs.get(name).and_then(Value::as_object).ok_or(format!(
        "the shared configuration `{name}` it names is not in `_plugin_configs`"
    ))?;
    let mut merged = base.clone();
    let own = plugin.get("config").and_then(Value::as_object);
    let set = own.into_iter().flatten().filter(|(_, v)| !v.is_null());
    for (key, value) in set {
        merged.insert(key.clone(), value.clone());
    }
    let mut plugin = plugin.clone();
    plugin["config"] = Value::Object(merged);
    if let Some(map) = plugin.as_object_mut() {
        map.remove("_config");
    }
    Ok(plugin)
}
