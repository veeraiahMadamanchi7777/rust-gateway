//! Kong consumers and their `keyauth_credentials`: developers, apps and
//! imported keys with the same values. Credentials of other kinds are
//! reported, never copied into the report.

use super::Reading;
use crate::emit::config::Record;
use crate::fields::Fields;
use crate::model::{Consumer, Scope};
use crate::report::Entry;
use serde_json::Value;

/// What Apigee accepts as a consumer key: "Consumer keys and secrets can
/// contain letters, numbers, underscores, and hyphens. No other special
/// characters are allowed." (organizations.developers.apps.keys/create).
fn importable(key: &str) -> bool {
    let fine = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    !key.is_empty() && key.chars().all(fine)
}

/// The report line for keys that cannot be imported; never their values.
fn refused_note(refused: &[&String]) -> String {
    let (count, verb, it) = match refused.len() {
        1 => ("1 key".to_string(), "holds", "it was not imported: its"),
        n => (format!("{n} keys"), "hold", "they were not imported: their"),
    };
    let placeholders = refused.iter().filter(|k| k.starts_with('$')).count();
    let hint = match placeholders {
        0 => String::new(),
        1 => "; 1 looks like a placeholder (`$NAME`) filled in when Kong starts: the real \
              value is needed, and is refused the same way if it is a JWT"
            .to_string(),
        n => format!(
            "; {n} look like placeholders (`$NAME`) filled in when Kong starts: the real \
             values are needed, and are refused the same way if they are JWTs"
        ),
    };
    format!(
        "{count} {verb} characters Apigee does not accept in a consumer key (only letters, \
         digits, `_` and `-`: organizations.developers.apps.keys/create), so {it} callers \
         need a new key{hint}"
    )
}

fn keys(fields: &mut Fields, notes: &mut Vec<String>) -> Vec<String> {
    let credentials = fields.value("keyauth_credentials").unwrap_or_default();
    let found = credentials.as_array().into_iter().flatten();
    let values: Vec<String> = found
        .filter_map(|c| c["key"].as_str().map(str::to_string))
        .collect();
    let refused: Vec<&String> = values.iter().filter(|k| !importable(k)).collect();
    if !refused.is_empty() {
        notes.push(refused_note(&refused));
    }
    values.into_iter().filter(|k| importable(k)).collect()
}

/// One consumer, its plugins kept for later.
pub fn read(value: &Value, cx: &mut Reading) {
    let mut fields = super::meta::entity(value);
    fields.covered(&["tags", "created_at", "updated_at"]);
    let id = fields.string("id");
    let custom_id = fields.string("custom_id");
    let name = fields.string("username").or(custom_id).unwrap_or_default();
    let label = format!("consumer `{name}`");
    if !super::valid_name(&name) {
        let reason = "its name cannot name an app (letters, digits, `-`, `_`)";
        return cx.report.add(Entry::not_translated(label, reason));
    }
    let mut notes = Vec::new();
    let keys = keys(&mut fields, &mut notes);
    let groups = groups(&mut fields);
    let plugins = fields.value("plugins").unwrap_or_default();
    for plugin in plugins.as_array().into_iter().flatten() {
        let found = (plugin.clone(), Scope::Global, Some(name.clone()));
        cx.raw_plugins.push(found);
    }
    for each in [Some(name.clone()), id].into_iter().flatten() {
        cx.consumer_refs.insert(each, name.clone());
    }
    notes.extend(fields.unread_notes());
    cx.report.add(Entry::with_notes(label, notes));
    let consumer = Consumer { name, keys, groups };
    cx.export.consumers.push(consumer);
}

/// The consumer's `acls`: the groups the `acl` plugin checks.
fn groups(fields: &mut Fields) -> Vec<String> {
    let acls = fields.value("acls").unwrap_or_default();
    let found = acls.as_array().into_iter().flatten();
    let names = found.filter_map(|a| a["group"].as_str().map(str::to_string));
    let mut groups: Vec<String> = Vec::new();
    for name in names {
        if !groups.contains(&name) {
            groups.push(name);
        }
    }
    groups
}

/// Every consumer, those the top-level lists name included, and the
/// key value map of their groups (`kong-acl-groups`: app name to
/// `admin, anon`, as Kong writes X-Consumer-Groups).
pub fn read_all(fields: &mut Fields, cx: &mut Reading) {
    let mut consumers = super::list(fields, "consumers");
    super::credentials::attach(fields, &mut consumers, cx);
    for consumer in &consumers {
        read(consumer, cx);
    }
    let entries: Vec<(String, String)> = cx
        .export
        .consumers
        .iter()
        .filter(|c| !c.groups.is_empty())
        .map(|c| (c.name.clone(), c.groups.join(", ")))
        .collect();
    if !entries.is_empty() {
        let map = super::ACL_GROUPS.to_string();
        cx.export.records.push(Record::Kvm(map, entries));
    }
}
