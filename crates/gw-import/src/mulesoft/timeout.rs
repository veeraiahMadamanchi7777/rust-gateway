//! Flex Gateway's response timeout: 15 seconds for every API instance,
//! or the `timeout` (in seconds) of a `response-timeout` policy
//! (policies-included-response-timeout.adoc). It is the target
//! connection's `io.timeout.millis`, a property of the proxy, not a
//! policy step, so the reader sets it rather than a jump.

use super::instance::Instance;
use super::policies::Raw;
use crate::fields::Fields;
use crate::model::{Api, Scope};
use crate::report::Entry;

/// The policy that sets the timeout.
pub const POLICY: &str = "response-timeout";

const PROPERTY: &str = "io.timeout.millis";

/// MuleSoft's default, in seconds.
const DEFAULT: i64 = 15;

fn set(api: &mut Api, seconds: i64) {
    api.properties.retain(|(name, _)| name != PROPERTY);
    let millis = (seconds * 1000).to_string();
    api.properties.push((PROPERTY.to_string(), millis));
}

/// Every proxy of a Flex instance waits 15 seconds unless told otherwise.
pub fn default(instance: &mut Instance) {
    for api in &mut instance.apis {
        if !api.properties.iter().any(|(name, _)| name == PROPERTY) {
            set(api, DEFAULT);
        }
    }
}

/// A `response-timeout` policy, on the proxies of its scopes.
pub fn apply(raw: &Raw, scopes: &[Scope], instance: &mut Instance) -> Entry {
    let mut fields = Fields::new(&raw.config);
    let seconds = fields.int("timeout").unwrap_or(DEFAULT);
    let mut notes = fields.unread_notes();
    notes.extend(fields.problems().iter().cloned());
    for scope in scopes {
        let name = match scope {
            Scope::Api(api) => api,
            Scope::Route(api, _) => {
                notes.push(format!(
                    "the timeout applies to every call of proxy `{api}`, not only those the rule's methods, host or headers select"
                ));
                api
            }
            Scope::Global => continue,
        };
        let found = instance.apis.iter_mut().find(|a| a.name == *name);
        found.into_iter().for_each(|api| set(api, seconds));
    }
    Entry::with_notes(raw.label(), notes)
}
