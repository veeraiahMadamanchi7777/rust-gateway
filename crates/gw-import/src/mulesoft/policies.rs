//! MuleSoft policies, wherever they were declared (a Flex policy binding
//! or an API instance's own list, an API Manager policy), to neutral
//! plugins with their scope: the whole API instance is each of its
//! proxies; a rule's path is the proxy that takes that path; a rule's
//! methods or host is a route of that proxy.

use super::instance::Instance;
use super::rules::{self, Rule};
use super::{paths, refusals, timeout};
use crate::model::{Plugin, Scope};
use crate::report::{Entry, Report};
use serde_json::Value;

/// A policy as the reader found it.
#[derive(Debug, Clone)]
pub struct Raw {
    /// As MuleSoft names it: `cors-flex` (Flex) or `cors` (API Manager).
    pub name: String,
    /// Where it was declared, for the report: ``binding `orders-cors` ``.
    pub whose: String,
    pub instance: String,
    /// The `rules` list, when there is one.
    pub rules: Option<Value>,
    pub config: Value,
    pub order: i64,
    /// Known to be a custom policy (not one of MuleSoft's).
    pub custom: bool,
}

impl Raw {
    /// The policy's name without Flex's `-flex` ending: the jump's name.
    pub fn short(&self) -> &str {
        self.name.strip_suffix("-flex").unwrap_or(&self.name)
    }

    pub fn label(&self) -> String {
        format!("policy `{}` ({})", self.short(), self.whose)
    }

    fn label_at(&self, scope: &Scope) -> String {
        let place = match scope {
            Scope::Route(api, route) => format!("route `{route}` of proxy `{api}`"),
            Scope::Api(api) => format!("proxy `{api}`"),
            Scope::Global => "global".into(),
        };
        format!("policy `{}` ({}, {place})", self.short(), self.whose)
    }
}

/// The proxies the rule's path selects (every proxy without one).
fn proxies(instance: &mut Instance, rule: &Rule) -> Result<Vec<String>, String> {
    let Some(regex) = &rule.path else {
        return Ok(instance.apis.iter().map(|a| a.name.clone()).collect());
    };
    let reason = format!("the rule path `{regex}` has no Apigee path pattern");
    let prefix = paths::selected(regex).ok_or(reason)?;
    let found = instance.proxy_under(&prefix);
    let reason = format!("no route of the API instance takes the rule path `{regex}`");
    Ok(vec![found.ok_or(reason)?])
}

fn scopes(instance: &mut Instance, rules: &[Rule]) -> Result<Vec<Scope>, String> {
    let mut found = Vec::new();
    for rule in rules {
        for api in proxies(instance, rule)? {
            let every = rule.methods.is_empty() && rule.hosts.is_empty();
            let scope = match every && rule.headers.is_empty() {
                true => Scope::Api(api),
                false => Scope::Route(api.clone(), instance.route_for(&api, rule)?),
            };
            if !found.contains(&scope) {
                found.push(scope);
            }
        }
    }
    match found.is_empty() {
        true => Err("its API instance was not translated".into()),
        false => Ok(found),
    }
}

fn plugins(raw: &Raw, scopes: Vec<Scope>) -> Vec<Plugin> {
    let one = scopes.len() == 1;
    let plugin = |scope: Scope| Plugin {
        name: raw.short().to_string(),
        label: if one {
            raw.label()
        } else {
            raw.label_at(&scope)
        },
        scope,
        consumer: None,
        config: raw.config.clone(),
        order: raw.order,
    };
    scopes.into_iter().map(plugin).collect()
}

fn instance<'a>(instances: &'a mut [Instance], name: &str) -> &'a mut Instance {
    let found = instances.iter_mut().find(|i| i.name == name);
    found.expect("a policy names an instance the reader kept")
}

/// Every policy to plugins in source order; the ones that cannot be
/// placed or translated are reported here.
pub fn resolve(raws: Vec<Raw>, instances: &mut [Instance], report: &mut Report) -> Vec<Plugin> {
    let mut parsed = Vec::new();
    for raw in raws {
        if let Some(reason) = refusals::refusal(&raw) {
            report.add(Entry::not_translated(raw.label(), reason));
            continue;
        }
        match rules::read_all(raw.rules.clone()) {
            Ok(rules) => parsed.push((raw, rules)),
            Err(reason) => report.add(Entry::not_translated(raw.label(), reason)),
        }
    }
    // Split the proxies first, so a policy of the whole instance applies
    // to proxies a later policy's rule splits off.
    for (raw, rules) in &parsed {
        let found = instance(instances, &raw.instance);
        for regex in rules.iter().filter_map(|r| r.path.as_ref()) {
            paths::selected(regex).map(|prefix| found.proxy_under(&prefix));
        }
    }
    let mut found = Vec::new();
    for (raw, rules) in parsed {
        let owner = instance(instances, &raw.instance);
        match scopes(owner, &rules) {
            Ok(scopes) if raw.short() == timeout::POLICY => {
                report.add(timeout::apply(&raw, &scopes, owner));
            }
            Ok(scopes) => found.extend(plugins(&raw, scopes)),
            Err(reason) => report.add(Entry::not_translated(raw.label(), reason)),
        }
    }
    found
}
