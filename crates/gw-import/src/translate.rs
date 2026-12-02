//! Running the jumps: one plugin at a time, with the core's guarantees
//! around each call (unknown plugins, unread fields, refusals, fidelity).

use crate::emit::config::Record;
use crate::fields::Fields;
use crate::jump::Registry;
use crate::model::{Plugin, Scope};
use crate::out::{Added, Out, Planned};
use crate::report::{Entry, Report};
use std::collections::BTreeSet;

/// A plugin and the policies its jump asked for.
#[derive(Debug, Clone)]
pub struct Translated {
    pub plugin: Plugin,
    pub policies: Vec<Planned>,
}

/// Everything the translations added.
#[derive(Debug, Default)]
pub struct Outcome {
    pub translated: Vec<Translated>,
    pub records: Vec<Record>,
}

/// The words policy names end with: where the plugin applies.
fn suffix(plugin: &Plugin) -> String {
    let place = match &plugin.scope {
        Scope::Global => "global".to_string(),
        Scope::Api(api) => api.clone(),
        Scope::Route(api, route) => format!("{api}-{route}"),
    };
    match (&plugin.scope, &plugin.consumer) {
        (Scope::Global, Some(consumer)) => consumer.clone(),
        (_, Some(consumer)) => format!("{place}-{consumer}"),
        (_, None) => place,
    }
}

/// One plugin: its report entry, and what it added when it was
/// translated at all.
fn one(registry: &Registry, plugin: &Plugin, taken: &BTreeSet<String>) -> (Entry, Option<Added>) {
    let label = plugin.label.clone();
    let Some(jump) = registry.get(&plugin.name) else {
        let reason = format!("no translation for the `{}` plugin", plugin.name);
        return (Entry::not_translated(label, reason), None);
    };
    let mut fields = Fields::new(&plugin.config);
    let mut out = Out::new(&suffix(plugin), taken);
    let result = jump(&mut fields, &mut out);
    let added = out.finish();
    if let Err(skip) = result {
        return (Entry::not_translated(label, skip.0), None);
    }
    if !fields.problems().is_empty() {
        let reason = fields.problems().join("; ");
        return (Entry::not_translated(label, reason), None);
    }
    let mut notes = added.approximations.clone();
    notes.extend(fields.unread_notes());
    (Entry::with_notes(label, notes), Some(added))
}

/// Translate every plugin, in order, adding one report entry each.
pub fn translate(registry: &Registry, plugins: Vec<Plugin>, report: &mut Report) -> Outcome {
    let mut outcome = Outcome::default();
    let mut taken = BTreeSet::new();
    for plugin in plugins {
        let (entry, added) = one(registry, &plugin, &taken);
        report.add(entry);
        let Some(Added {
            policies, records, ..
        }) = added
        else {
            continue;
        };
        let names = policies.iter().filter_map(|p| p.policy.attribute("name"));
        taken.extend(names.map(str::to_string));
        outcome.records.extend(records);
        outcome.translated.push(Translated { plugin, policies });
    }
    outcome
}
