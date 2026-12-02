//! Kong plugins, wherever they are declared (globally, on a service, a
//! route or a consumer, or at the top level naming those), to the
//! neutral `Plugin` with its scope and Kong's order. The fields every
//! plugin has (Kong's `kong/db/schema/entities/plugins.lua`) are read
//! here; `config` is the jump's.

use crate::fields::Fields;
use crate::model::{Plugin, Scope};
use crate::report::Entry;
use serde_json::{Map, Value};

/// Kong runs plugins by priority, highest first.
const PRIORITIES: &[(&str, i64)] = &[
    ("pre-function", 1_000_000),
    ("correlation-id", 100_001),
    ("bot-detection", 2500),
    ("cors", 2000),
    ("jwt", 1450),
    ("oauth2", 1400),
    ("key-auth", 1250),
    ("basic-auth", 1100),
    ("hmac-auth", 1030),
    ("ip-restriction", 990),
    ("request-size-limiting", 951),
    ("acl", 950),
    ("rate-limiting", 910),
    ("rate-limiting-advanced", 910),
    ("request-transformer", 801),
    ("response-transformer", 800),
    ("proxy-cache", 100),
    ("request-termination", 2),
    ("post-function", -1000),
];

fn order(name: &str) -> i64 {
    let found = PRIORITIES.iter().find(|(n, _)| *n == name);
    -found.map_or(0, |(_, priority)| *priority)
}

/// How the report names a plugin, in Kong's words.
pub fn label(name: &str, scope: &Scope, consumer: Option<&str>) -> String {
    let mut whose = match scope {
        Scope::Global => "global".to_string(),
        Scope::Api(api) => format!("service `{api}`"),
        Scope::Route(_, route) => format!("route `{route}`"),
    };
    if let Some(consumer) = consumer {
        whose = match scope {
            Scope::Global => format!("consumer `{consumer}`"),
            _ => format!("{whose}, consumer `{consumer}`"),
        };
    }
    format!("plugin `{name}` ({whose})")
}

/// Identity and placement fields: they carry no behaviour of their own
/// ("The instance name itself doesn't affect processing").
fn defaults(fields: &mut Fields) {
    let identity = ["id", "tags", "instance_name", "created_at", "updated_at"];
    fields.covered(&identity);
    fields.covered(&["service", "route", "consumer"]);
    fields.defaults(&[("run_on", "first")]);
}

/// The protocols a plugin is limited to, when none of them is one this
/// gateway serves (HTTP and HTTPS).
fn elsewhere(fields: &mut Fields) -> Option<Vec<String>> {
    let protocols = fields.strings("protocols").unwrap_or_default();
    let served = |p: &String| p == "http" || p == "https";
    (!protocols.is_empty() && !protocols.iter().any(served)).then_some(protocols)
}

/// Plugin-level settings the plugin's translation reports as its own
/// fields: `ordering` and `run_on` (approximated unless a jump honours
/// them), `partials` (shared settings, such as Redis, a jump may cover).
fn carried(fields: &mut Fields, mut config: Value) -> Value {
    let pending = fields.unread();
    for name in ["ordering", "partials", "run_on"] {
        let Some(value) = fields.value(name) else {
            continue;
        };
        if !pending.iter().any(|p| p == name) {
            continue;
        }
        if !config.is_object() {
            config = Value::Object(Map::new());
        }
        config[name] = value;
    }
    config
}

fn disabled(fields: &mut Fields, label: &str) -> Option<Entry> {
    if fields.bool("enabled") == Some(false) {
        let remark = "disabled in Kong; nothing was written";
        return Some(Entry::translated_with(label, remark));
    }
    let protocols = elsewhere(fields)?;
    let list: Vec<String> = protocols.iter().map(|p| format!("`{p}`")).collect();
    let remark = format!(
        "it runs only for {} calls, which this gateway does not serve; nothing was written",
        list.join(", ")
    );
    Some(Entry::translated_with(label, remark))
}

/// Why a plugin is not translated, or why nothing is written for it.
fn refused(fields: &mut Fields, label: &str) -> Option<Entry> {
    if let Some(entry) = disabled(fields, label) {
        return Some(entry);
    }
    if fields.value("consumer_group").is_some() {
        let reason = "a plugin scoped to a consumer group is not translated";
        return Some(Entry::not_translated(label, reason));
    }
    if fields.value("condition").is_some() {
        let reason = "`condition`, a CEL expression that decides for each call whether the \
                      plugin runs, is not translated";
        return Some(Entry::not_translated(label, reason));
    }
    None
}

/// One plugin at `scope`; an entry instead when there is nothing to
/// translate or it cannot be.
pub fn read(value: &Value, scope: Scope, consumer: Option<String>) -> Result<Plugin, Entry> {
    let mut fields = super::meta::entity(value);
    defaults(&mut fields);
    let name = fields.string("name").unwrap_or_default();
    let label = label(&name, &scope, consumer.as_deref());
    if let Some(entry) = refused(&mut fields, &label) {
        return Err(entry);
    }
    let config = fields.value("config").unwrap_or_default();
    let config = carried(&mut fields, config);
    let unread = fields.unread();
    if let Some(field) = unread.first() {
        let reason = format!("`{field}` on the plugin is not translated");
        return Err(Entry::not_translated(label, reason));
    }
    Ok(Plugin {
        order: order(&name),
        name,
        scope,
        consumer,
        config,
        label,
    })
}
