//! Consumer credentials and groups declared at the top level of the file
//! (`acls`, `keyauth_credentials`, ... naming their `consumer`), as
//! Kong's own declarative format and Supabase's kong.yml write them: each
//! entry goes to the consumer it names and is read with it.

use super::{reference, Reading};
use crate::fields::Fields;
use crate::report::Entry;
use serde_json::Value;

const LISTS: [&str; 7] = [
    "acls",
    "keyauth_credentials",
    "basicauth_credentials",
    "jwt_secrets",
    "hmacauth_credentials",
    "oauth2_credentials",
    "mtls_auth_credentials",
];

fn owner<'c>(consumers: &'c mut [Value], name: &str) -> Option<&'c mut Value> {
    let named = |c: &&mut Value| {
        ["username", "custom_id", "id"]
            .iter()
            .any(|k| c[*k].as_str() == Some(name))
    };
    consumers.iter_mut().find(named)
}

/// Move the top-level lists into the consumers they name.
pub fn attach(fields: &mut Fields, consumers: &mut [Value], cx: &mut Reading) {
    for list in LISTS {
        let Some(entries) = fields.value(list).and_then(|v| v.as_array().cloned()) else {
            continue;
        };
        let mut lost = 0;
        for entry in entries {
            let name = reference(&entry["consumer"]).unwrap_or_default();
            let Some(consumer) = owner(consumers, &name) else {
                lost += 1;
                continue;
            };
            if !consumer[list].is_array() {
                consumer[list] = Value::Array(Vec::new());
            }
            if let Some(items) = consumer[list].as_array_mut() {
                items.push(entry);
            }
        }
        let label = format!("`{list}`");
        cx.report.add(match lost {
            0 => Entry::translated_with(label, "each entry is read with the consumer it names"),
            n => Entry::not_translated(label, format!("{n} name a consumer not in the export")),
        });
    }
}
