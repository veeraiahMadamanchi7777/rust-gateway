//! Kong plugins, wherever they are declared (globally, on a service, a
//! route or a consumer, or at the top level naming those), to the
//! neutral `Plugin` with its scope and Kong's order.

use crate::fields::Fields;
use crate::model::{Plugin, Scope};
use crate::report::Entry;
use serde_json::Value;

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

fn defaults(fields: &mut Fields) {
    let identity = ["id", "tags", "instance_name", "created_at", "updated_at"];
    fields.covered(&identity);
    fields.covered(&["service", "route", "consumer"]);
    fields.defaults(&[("protocols", r#"["grpc","grpcs","http","https"]"#)]);
}

/// One plugin at `scope`; an entry instead when there is nothing to
/// translate or it cannot be.
pub fn read(value: &Value, scope: Scope, consumer: Option<String>) -> Result<Plugin, Entry> {
    let mut fields = Fields::new(value);
    defaults(&mut fields);
    let name = fields.string("name").unwrap_or_default();
    let label = label(&name, &scope, consumer.as_deref());
    if fields.bool("enabled") == Some(false) {
        return Err(Entry::translated_with(
            label,
            "disabled in Kong; nothing was written",
        ));
    }
    if fields.value("consumer_group").is_some() {
        let reason = "a plugin scoped to a consumer group is not translated";
        return Err(Entry::not_translated(label, reason));
    }
    let config = fields.value("config").unwrap_or_default();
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
