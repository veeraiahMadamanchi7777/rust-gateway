//! Kong entities declared apart from their owner: top-level routes that
//! name their service, top-level plugins that name a service, route or
//! consumer.

use super::{plugins, reference, services, Reading};
use crate::model::Scope;
use crate::report::Entry;
use serde_json::Value;

fn service_name(value: &Value, cx: &Reading) -> Option<String> {
    let text = reference(&value["service"])?;
    Some(cx.service_refs.get(&text).cloned().unwrap_or(text))
}

/// Every service with its routes, those declared at the top level too.
pub fn services(services: &[Value], mut routes: Vec<Value>, cx: &mut Reading) {
    for service in services {
        let name = service["name"].as_str().unwrap_or_default().to_string();
        if let Some(id) = service["id"].as_str() {
            cx.service_refs.insert(id.to_string(), name.clone());
        }
        cx.service_refs.insert(name.clone(), name);
    }
    for service in services {
        let name = service["name"].as_str().unwrap_or_default();
        let (mine, rest): (Vec<Value>, Vec<Value>) = routes
            .into_iter()
            .partition(|r| service_name(r, cx).as_deref() == Some(name));
        routes = rest;
        services::read(service, mine, cx);
    }
    for route in routes {
        let name = route["name"].as_str().unwrap_or("a route").to_string();
        let reason = "the service it names is not in the export";
        cx.report
            .add(Entry::not_translated(format!("route `{name}`"), reason));
    }
}

/// The scope a top-level plugin's `service`, `route` and `consumer` give it.
fn scope(value: &Value, cx: &Reading) -> Result<(Scope, Option<String>), String> {
    let consumer = reference(&value["consumer"]);
    let consumer = consumer.map(|c| cx.consumer_refs.get(&c).cloned().unwrap_or(c));
    if let Some(route) = reference(&value["route"]) {
        let found = cx.route_refs.get(&route).cloned();
        return found
            .map(|s| (s, consumer))
            .ok_or(format!("the route `{route}` it names is not in the export"));
    }
    match service_name(value, cx) {
        Some(service) if cx.service_refs.contains_key(&service) => {
            Ok((Scope::Api(service), consumer))
        }
        Some(service) => Err(format!(
            "the service `{service}` it names is not in the export"
        )),
        None => Ok((Scope::Global, consumer)),
    }
}

pub fn top_level_plugins(values: &[Value], cx: &mut Reading) {
    for value in values {
        match scope(value, cx) {
            Ok((scope, consumer)) => cx.raw_plugins.push((value.clone(), scope, consumer)),
            Err(reason) => {
                let name = value["name"].as_str().unwrap_or_default();
                let label = plugins::label(name, &Scope::Global, None);
                cx.report.add(Entry::not_translated(label, reason));
            }
        }
    }
}

/// Every plugin found, read into the export.
pub fn plugins(cx: &mut Reading) {
    let raw = std::mem::take(&mut cx.raw_plugins);
    for (value, scope, consumer) in raw {
        let read = super::meta::shared(&value, &cx.plugin_configs).map_err(|reason| {
            let name = value["name"].as_str().unwrap_or_default();
            Entry::not_translated(plugins::label(name, &scope, consumer.as_deref()), reason)
        });
        match read.and_then(|value| plugins::read(&value, scope, consumer)) {
            Ok(plugin) => cx.export.plugins.push(plugin),
            Err(entry) => cx.report.add(entry),
        }
    }
}
