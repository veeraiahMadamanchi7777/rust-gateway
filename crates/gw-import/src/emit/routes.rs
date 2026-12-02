//! How an API's routes become proxy endpoints: one endpoint per distinct
//! path prefix (its base path), and inside it one conditional flow per
//! route, by verb and host.

use crate::model::{Api, Route};

/// One proxy endpoint: a base path and the routes that start there.
pub struct Endpoint<'a> {
    pub name: String,
    pub base_path: String,
    /// The most specific route first: Apigee runs the first flow whose
    /// condition holds.
    pub routes: Vec<&'a Route>,
}

impl Endpoint<'_> {
    /// The target endpoint a route's calls go to: `default` sends the
    /// path after the base path; `keep-<endpoint>` keeps the base path.
    pub fn target_of(&self, route: &Route) -> String {
        match route.strip_path {
            true => "default".to_string(),
            false => format!("keep-{}", self.name),
        }
    }

    /// True when some route takes every call that reaches the endpoint.
    pub fn has_catch_all(&self) -> bool {
        self.routes.iter().any(|r| condition(r).is_none())
    }
}

fn normalized(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    match trimmed.is_empty() {
        true => "/".to_string(),
        false => trimmed.to_string(),
    }
}

/// `/v1/orders` becomes `v1-orders`; `/` becomes `root`.
fn endpoint_name(base_path: &str) -> String {
    let name: String = base_path
        .trim_matches('/')
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    match name.is_empty() {
        true => "root".to_string(),
        false => name,
    }
}

/// The proxy endpoints of an API, in the order of their first route.
pub fn endpoints(api: &Api) -> Vec<Endpoint<'_>> {
    let mut found: Vec<Endpoint> = Vec::new();
    for route in &api.routes {
        let paths = match route.paths.is_empty() {
            true => vec!["/".to_string()],
            false => route.paths.iter().map(|p| normalized(p)).collect(),
        };
        for path in paths {
            match found.iter_mut().find(|e| e.base_path == path) {
                Some(endpoint) => endpoint.routes.push(route),
                None => found.push(Endpoint {
                    name: endpoint_name(&path),
                    base_path: path,
                    routes: vec![route],
                }),
            }
        }
    }
    if found.len() == 1 {
        found[0].name = "default".to_string();
    }
    for endpoint in &mut found {
        endpoint
            .routes
            .sort_by_key(|r| std::cmp::Reverse(specificity(r)));
    }
    found
}

fn specificity(route: &Route) -> usize {
    usize::from(!route.methods.is_empty()) + usize::from(!route.hosts.is_empty())
}

fn any_of(variable: &str, values: &[String], op: &str) -> String {
    let each: Vec<String> = values
        .iter()
        .map(|v| format!("{variable} {op} \"{v}\""))
        .collect();
    format!("({})", each.join(" or "))
}

/// A host as the regular expression of a `~~` condition: `*.example.com`
/// matches any subdomain, and any port is allowed.
fn host_pattern(host: &str) -> String {
    let escaped = host.replace('.', "\\.").replace('*', "[^.]+");
    format!("{escaped}(:[0-9]+)?")
}

/// The flow condition of a route: its verbs and hosts. `None` when the
/// route takes every call that reaches its endpoint.
pub fn condition(route: &Route) -> Option<String> {
    let mut parts = Vec::new();
    if !route.methods.is_empty() {
        parts.push(any_of("request.verb", &route.methods, "="));
    }
    if !route.hosts.is_empty() {
        let patterns: Vec<String> = route.hosts.iter().map(|h| host_pattern(h)).collect();
        parts.push(any_of("request.header.host", &patterns, "~~"));
    }
    (!parts.is_empty()).then(|| parts.join(" and "))
}
