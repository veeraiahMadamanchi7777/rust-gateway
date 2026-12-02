//! The `route` and `route-weighted` policies: PolicyBindings that route an
//! API instance's calls to `Service`s, the way MuleSoft documents for an
//! `ApiInstance` without `spec.services`. Routing is not a jump: each
//! rule becomes a way into the instance, as a service's route rule does.
//!
//! ```yaml
//! policyRef: {name: route}
//! config: {destinationPath: /orders, destinationRef: {name: orders-svc}}
//! rules: [{path: /v1(/.*)}]
//! ```

use super::super::instance::Way;
use super::super::rules::{self, Rule};
use super::super::upstreams::{extended, weighted};
use super::super::{paths, Reading};
use super::name;
use crate::fields::Fields;
use crate::model::Upstream;
use crate::report::Entry;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// True for a binding of `route` or `route-weighted`.
pub fn is_route(doc: &Value) -> bool {
    let policy = doc["spec"]["policyRef"]["name"].as_str();
    matches!(policy, Some("route" | "route-weighted"))
}

/// One rule's way in: to `base`, followed by the part of the path the
/// rule's path keeps.
pub fn way(rule: Rule, service: &str, base: &Upstream) -> Result<Way, String> {
    let regex = rule.path.unwrap_or(".*".into());
    let reason = format!(
        "the path `{regex}` is not of the form `/prefix(/.*)`, `/prefix/.*` or `/path()`; \
         add a conditional flow for it by hand"
    );
    let found = paths::routed(&regex).ok_or(reason)?;
    Ok(Way {
        service: service.into(),
        path: found.prefix,
        upstream: extended(base, &found.kept),
        methods: rule.methods,
        hosts: rule.hosts,
        headers: rule.headers,
        exact: found.exact,
    })
}

/// The `Service`s of the export by name, and the ones used so far.
pub struct Services<'a> {
    pub addresses: &'a BTreeMap<String, String>,
    pub used: &'a mut BTreeSet<String>,
}

/// A `destinationRef` with its `destinationPath`: the Service's origin,
/// and the path after it.
fn destination(fields: &mut Fields, services: &mut Services) -> Result<(String, String), String> {
    let mut reference = fields
        .object("destinationRef")
        .ok_or("it has no `destinationRef`")?;
    reference.defaults(&[("kind", "Service")]);
    reference.covered(&["namespace"]);
    let wanted = reference
        .string("name")
        .ok_or("its `destinationRef` has no `name`")?;
    if let Some(field) = reference.unread().first() {
        return Err(format!("`destinationRef.{field}` is not translated"));
    }
    services.used.insert(wanted.clone());
    let text = services.addresses.get(&wanted);
    let text = text.ok_or(format!(
        "the Service `{wanted}` it names is not in the export"
    ))?;
    let (origin, path) = paths::url(text).ok_or(format!("`{text}` is not an http(s) URL"))?;
    let destination = fields.string("destinationPath").unwrap_or_default();
    let destination = destination.trim_end_matches('/');
    if !paths::literal(destination) {
        return Err(format!(
            "the destinationPath `{destination}` is not a literal path"
        ));
    }
    Ok((origin, format!("{path}{destination}")))
}

/// The upstream of `route-weighted`'s `routes`: one Service, or target
/// servers behind a weighted load balancer when all take the same path.
fn balanced(
    config: &mut Fields,
    binding: &str,
    services: &mut Services,
) -> Result<Upstream, String> {
    let list = config.value("routes").and_then(|r| r.as_array().cloned());
    let mut found = Vec::new();
    for item in list.unwrap_or_default() {
        let mut fields = Fields::new(&item);
        let weight = fields.int("weight").ok_or("a route has no `weight`")?;
        let (origin, path) = destination(&mut fields, services)?;
        if let Some(field) = fields.unread().first() {
            return Err(format!("`routes.{field}` is not translated"));
        }
        found.push((origin, path, weight.clamp(1, 100) as u32));
    }
    let (_, path, _) = found
        .first()
        .ok_or("`routes` lists no upstream service")?
        .clone();
    if found.len() == 1 {
        return Ok(Upstream::Url(format!("{}{path}", found[0].0)));
    }
    if let Some((_, other, _)) = found.iter().find(|(_, p, _)| *p != path) {
        return Err(format!(
            "its routes go to different paths (`{path}` and `{other}`): one target endpoint's \
             load balancer sends every server the same path; split the traffic by hand"
        ));
    }
    let origins: Vec<(String, u32)> = found.into_iter().map(|(o, _, w)| (o, w)).collect();
    weighted(binding, &origins, &path).ok_or("its Services mix `http` and `https`".into())
}

/// The binding's API instance and ways in.
fn ways(
    spec: &mut Fields,
    policy: &str,
    binding: &str,
    services: &mut Services,
) -> Result<(String, Vec<Way>), String> {
    let mut target = spec.object("targetRef").unwrap_or_default();
    target.defaults(&[("kind", "ApiInstance")]);
    target.covered(&["namespace"]);
    let instance = target.string("name").unwrap_or_default();
    if let Some(field) = target.unread().first() {
        return Err(format!("`targetRef.{field}` is not translated"));
    }
    let mut config = spec.object("config").unwrap_or_default();
    let base = match policy {
        "route" => {
            let (origin, path) = destination(&mut config, services)?;
            Upstream::Url(format!("{origin}{path}"))
        }
        _ => balanced(&mut config, binding, services)?,
    };
    if let Some(field) = config.unread().first() {
        return Err(format!("`config.{field}` is not translated"));
    }
    let rules = rules::read_all(spec.value("rules"))?;
    let found = rules.into_iter().map(|r| way(r, binding, &base));
    Ok((instance, found.collect::<Result<_, _>>()?))
}

/// A `route` or `route-weighted` binding, added to its API instance.
pub fn read(doc: &Value, services: &mut Services, cx: &mut Reading) {
    let mut spec = Fields::new(&doc["spec"]);
    let mut policy_ref = spec.object("policyRef").unwrap_or_default();
    policy_ref.covered(&["kind", "namespace"]);
    let policy = policy_ref.string("name").unwrap_or_default();
    let binding = name(doc);
    let label = format!("policy `{policy}` (binding `{binding}`)");
    spec.covered(&["order"]);
    let added = ways(&mut spec, &policy, &binding, services).and_then(|(instance, ways)| {
        let found = cx.instances.iter_mut().find(|i| i.name == instance);
        let found = found.ok_or(format!(
            "the API instance `{instance}` it names is not in the export"
        ))?;
        ways.into_iter().try_for_each(|w| found.add(w))
    });
    let entry = match added {
        Ok(()) => Entry::with_notes(label, spec.unread_notes()),
        Err(reason) => Entry::not_translated(label, reason),
    };
    cx.report.add(entry);
}
