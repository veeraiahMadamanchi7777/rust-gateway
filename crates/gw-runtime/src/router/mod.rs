//! Finds the proxy endpoint for a request: the environment group by Host
//! header, then the longest matching base path among its proxies.

mod base_path;

pub use base_path::BasePath;

use crate::deployment::compiled::CompiledProxy;
use crate::deployment::Environment;
use crate::error::DeployError;
use crate::spec::EnvGroup;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The outcome of routing one request.
#[derive(Clone)]
pub struct Matched {
    pub env: Arc<Environment>,
    pub proxy: Arc<CompiledProxy>,
    /// Index into the proxy's proxy endpoints.
    pub endpoint: usize,
    pub suffix: String,
}

struct Route {
    env: Arc<Environment>,
    proxy: Arc<CompiledProxy>,
    endpoint: usize,
}

impl Route {
    fn pattern(&self) -> &BasePath {
        &self.proxy.proxy_endpoints[self.endpoint].pattern
    }

    fn label(&self) -> String {
        format!("{}/{}", self.env.name, self.proxy.name)
    }
}

struct Group {
    name: String,
    hostnames: Vec<String>,
    routes: Vec<Route>,
}

#[derive(Default)]
pub struct Router {
    groups: Vec<Group>,
}

/// The host name of a Host header: lower case, without the port.
fn host_name(host: &str) -> String {
    let name = match host.rfind(':') {
        Some(colon) if !host.ends_with(']') => &host[..colon],
        _ => host,
    };
    name.to_ascii_lowercase()
}

fn routes_of(env: &Arc<Environment>) -> impl Iterator<Item = Route> + '_ {
    env.proxies.iter().flat_map(move |proxy| {
        (0..proxy.proxy_endpoints.len()).map(move |endpoint| Route {
            env: env.clone(),
            proxy: proxy.clone(),
            endpoint,
        })
    })
}

fn add_route(group: &mut Group, route: Route) -> Result<(), DeployError> {
    if let Some(existing) = group.routes.iter().find(|r| r.pattern() == route.pattern()) {
        return Err(DeployError::BasePathConflict {
            base_path: route.proxy.proxy_endpoints[route.endpoint]
                .base_path
                .clone(),
            first: existing.label(),
            second: route.label(),
        });
    }
    group.routes.push(route);
    Ok(())
}

impl Router {
    pub fn build(
        groups: &[EnvGroup],
        environments: &BTreeMap<String, Arc<Environment>>,
    ) -> Result<Router, DeployError> {
        let mut router = Router::default();
        for spec in groups {
            let mut group = Group {
                name: spec.name.clone(),
                hostnames: spec.hostnames.iter().map(|h| host_name(h)).collect(),
                routes: Vec::new(),
            };
            for name in &spec.environments {
                let env =
                    environments
                        .get(name)
                        .ok_or_else(|| DeployError::UnknownEnvironment {
                            group: group.name.clone(),
                            environment: name.clone(),
                        })?;
                for route in routes_of(env) {
                    add_route(&mut group, route)?;
                }
            }
            router.groups.push(group);
        }
        Ok(router)
    }

    pub fn find(&self, host: &str, path: &str) -> Option<Matched> {
        let host = host_name(host);
        let group = self.groups.iter().find(|g| g.hostnames.contains(&host))?;
        let matching = group.routes.iter().filter_map(|route| {
            let suffix = route.pattern().suffix(path)?;
            Some((route, suffix))
        });
        let (route, suffix) = matching.max_by_key(|(route, _)| route.pattern().rank())?;
        Some(Matched {
            env: route.env.clone(),
            proxy: route.proxy.clone(),
            endpoint: route.endpoint,
            suffix: suffix.to_string(),
        })
    }
}
