//! The one writer: the neutral model plus placed policies to bundle
//! directories and configuration files, shared by every kit.

pub mod bundle;
pub mod config;
mod flow;
pub mod identity;
pub mod proxy;
pub mod route_extra;
pub mod routes;
mod shared_flow;
pub mod target;

use crate::model::{Api, Export};
use crate::node::Node;
use crate::place::Placement;
use config::{Config, Record};
use std::collections::BTreeMap;

/// Paths under the output directory and their contents.
pub type Files = BTreeMap<String, String>;

/// What the emitter wrote.
#[derive(Debug, Default, Clone)]
pub struct Emitted {
    pub files: Files,
    /// How many credentials went to the config files.
    pub secrets: usize,
    /// The bundle directories, in the order to deploy them: shared flows
    /// first.
    pub bundles: Vec<String>,
}

fn no_route_name(api: &Api) -> String {
    format!("RaiseFault-no-route-{}", api.name)
}

fn api_bundle(api: &Api, placement: &Placement, source: &str, files: &mut Files) {
    let endpoints = routes::endpoints(api);
    let steps = placement.api(&api.name);
    let no_route = no_route_name(api);
    let proxies: Vec<Node> = endpoints
        .iter()
        .map(|e| proxy::proxy_endpoint(e, &steps, &no_route))
        .collect();
    let mut policies: Vec<Node> = placement
        .policies_of(&api.name)
        .into_iter()
        .cloned()
        .collect();
    policies.extend(target::own_policies(&endpoints));
    if endpoints.iter().any(|e| !e.has_catch_all()) {
        policies.push(proxy::no_route_policy(&no_route));
    }
    let description = format!("Imported from {source}.");
    let proxy = bundle::Proxy {
        name: &api.name,
        description: &description,
        targets: target::target_endpoints(api, &endpoints),
        proxies,
        policies,
    };
    bundle::proxy_bundle(proxy, files);
}

/// Write every bundle and configuration file.
pub fn emit(
    export: &Export,
    placement: &Placement,
    records: Vec<Record>,
    source: &str,
    env: &str,
) -> Emitted {
    let mut emitted = Emitted::default();
    let mut config = Config::default();
    let shared = shared_flow::emit(placement, &mut config, &mut emitted.files);
    emitted.bundles.extend(shared);
    for api in &export.apis {
        api_bundle(api, placement, source, &mut emitted.files);
        config.add_servers(target::target_servers(api));
        emitted.bundles.push(api.name.clone());
    }
    for record in records {
        config.add(record);
    }
    emitted.secrets = identity::emit(export, env, &mut config);
    config.write(env, &mut emitted.files);
    emitted
}
