//! A Flex `ApiInstance`: the listener's address (its path is the base
//! path), the services with their routes, and the instance's own
//! `policies` list.
//!
//! ```yaml
//! spec:
//!   address: http://0.0.0.0:8081/shop
//!   services:
//!     orders:
//!       address: https://orders.internal.example.com
//!       routes:
//!       - rules: [{path: /orders(/.*), methods: GET|POST}]
//!         config: {destinationPath: /v1}
//! ```

use super::super::instance::{Instance, Way};
use super::super::{paths, rules, Reading};
use super::{binding, name};
use crate::fields::Fields;
use crate::report::Entry;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// The service's address: its own, or the `Service` its `ref` names.
fn address(
    fields: &mut Fields,
    services: &BTreeMap<String, String>,
    used: &mut BTreeSet<String>,
) -> Result<String, String> {
    if let Some(address) = fields.string("address") {
        return Ok(address);
    }
    let mut reference = fields
        .object("ref")
        .ok_or("it has no `address` and no `ref`")?;
    reference.defaults(&[("kind", "Service")]);
    let wanted = reference.string("name").ok_or("its `ref` has no `name`")?;
    let found = services.get(&wanted).cloned();
    used.insert(wanted.clone());
    found.ok_or(format!(
        "the Service `{wanted}` it names is not in the export"
    ))
}

/// The ways in of one route: one per rule.
fn ways(route: &Value, service: &str, url: &(String, String)) -> Result<Vec<Way>, String> {
    let mut fields = Fields::new(route);
    let mut config = fields.object("config").unwrap_or_default();
    let destination = config.string("destinationPath").unwrap_or_default();
    let destination = destination.trim_end_matches('/');
    if !paths::literal(destination) {
        return Err(format!(
            "the destinationPath `{destination}` is not a literal path"
        ));
    }
    let rules = rules::read_all(fields.value("rules"))?;
    if let Some(field) = fields.unread().into_iter().chain(config.unread()).next() {
        return Err(format!("`{field}` on the route is not translated"));
    }
    let way = |rule: rules::Rule| {
        let regex = rule.path.unwrap_or("(/.*)".into());
        let reason = format!("the path `{regex}` is not of the form `/prefix(/.*)`; add a conditional flow for it by hand");
        let (prefix, kept) = paths::forwarded(&regex).ok_or(reason)?;
        let upstream = format!("{}{}{destination}{kept}", url.0, url.1);
        let (methods, hosts) = (rule.methods, rule.hosts);
        let service = service.to_string();
        Ok(Way {
            service,
            path: prefix,
            upstream,
            methods,
            hosts,
        })
    };
    rules.into_iter().map(way).collect()
}

struct Context<'a> {
    instance: Instance,
    services: &'a BTreeMap<String, String>,
    used: &'a mut BTreeSet<String>,
}

fn service(
    name: &str,
    value: &Value,
    cx: &mut Context,
    reading: &mut Reading,
) -> Result<(), String> {
    let mut fields = Fields::new(value);
    let text = address(&mut fields, cx.services, cx.used)?;
    let url = paths::url(&text).ok_or(format!("`{text}` is not an http(s) URL without query"))?;
    let routes = fields.value("routes").and_then(|r| r.as_array().cloned());
    if let Some(field) = fields.unread().first() {
        return Err(format!("`{field}` on the service is not translated"));
    }
    let routes = routes
        .filter(|r| !r.is_empty())
        .unwrap_or(vec![Value::Object(Map::new())]);
    for (index, route) in routes.iter().enumerate() {
        let added = ways(route, name, &url)
            .and_then(|ways| ways.into_iter().try_for_each(|w| cx.instance.add(w)));
        if let Err(reason) = added {
            let whose = format!("service `{name}` (API instance `{}`)", cx.instance.name);
            let label = format!("route {} of {whose}", index + 1);
            reading.report.add(Entry::not_translated(label, reason));
        }
    }
    Ok(())
}

fn listener(spec: &mut Fields, notes: &mut Vec<String>) -> Result<String, String> {
    let address = spec.string("address").ok_or("it has no `address`")?;
    let (origin, path) =
        paths::url(&address).ok_or(format!("`{address}` is not an http(s) address"))?;
    if origin.starts_with("https") {
        notes.push("the listener's TLS (`https` address) is the gateway's own listener and environment group".into());
    }
    Ok(path)
}

/// One `ApiInstance`, added to the reading with its entry.
pub fn read(
    doc: &Value,
    services: &BTreeMap<String, String>,
    used: &mut BTreeSet<String>,
    custom: &BTreeSet<String>,
    reading: &mut Reading,
) {
    let mut fields = Fields::new(doc);
    fields.covered(&["apiVersion", "kind", "metadata"]);
    let instance_name = name(doc);
    let label = format!("API instance `{instance_name}`");
    let mut spec = fields.object("spec").unwrap_or_default();
    let mut notes = Vec::new();
    let base = match listener(&mut spec, &mut notes) {
        Ok(base) => base,
        Err(reason) => return reading.report.add(Entry::not_translated(label, reason)),
    };
    let instance = Instance::new(&instance_name, &base);
    let mut cx = Context {
        instance,
        services,
        used,
    };
    let listed = spec
        .value("services")
        .and_then(|s| s.as_object().cloned())
        .unwrap_or_default();
    for (service_name, value) in &listed {
        if let Err(reason) = service(service_name, value, &mut cx, reading) {
            let entry = format!("service `{service_name}` (API instance `{instance_name}`)");
            reading.report.add(Entry::not_translated(entry, reason));
        }
    }
    let policies = spec
        .value("policies")
        .and_then(|p| p.as_array().cloned())
        .unwrap_or_default();
    notes.extend(spec.unread_notes());
    notes.extend(fields.unread_notes());
    reading.report.add(Entry::with_notes(label, notes));
    reading.instances.push(cx.instance);
    binding::inline(&policies, &instance_name, custom, reading);
}
