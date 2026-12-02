//! How an API's routes become proxy endpoints: one endpoint per distinct
//! path prefix (its base path), and inside it one conditional flow per
//! route, by verb and host.

use super::route_extra::{own_target, pattern_condition, pattern_rank};
use crate::model::{Api, Destination, Route};

/// A route as one endpoint sees it.
pub struct Reached<'a> {
    pub route: &'a Route,
    /// The route's path prefix this endpoint's base path starts with.
    pub prefix: String,
}

/// One proxy endpoint: a base path and the routes a call to it may take.
/// Besides the routes of that path, the routes of shorter paths that
/// are prefixes of it come after them, as Kong's router would fall back
/// to them.
pub struct Endpoint<'a> {
    pub name: String,
    pub base_path: String,
    /// The most specific route first: Apigee runs the first flow whose
    /// condition holds.
    pub routes: Vec<Reached<'a>>,
}

impl Endpoint<'_> {
    /// The path that goes between the upstream's path and the path after
    /// this endpoint's base path: what the route does not strip.
    pub fn kept(&self, reached: &Reached) -> String {
        let stripped = match reached.prefix.as_str() {
            "/" => "",
            prefix => prefix,
        };
        match reached.route.strip_path {
            true => self.base_path[stripped.len()..].to_string(),
            false => self.base_path.clone(),
        }
    }

    /// The target endpoint a route's calls go to: `default` when nothing
    /// is kept, else one named after the kept path (`keep-orders`); a
    /// route with a URL of its own has its own; `None` when the route's
    /// policies answer.
    pub fn target_of(&self, reached: &Reached) -> Option<String> {
        match reached.route.destination {
            Destination::Upstream => Some(target_name(&self.kept(reached))),
            Destination::Url(_) | Destination::Template(_) => Some(own_target(self, reached)),
            Destination::Answered => None,
        }
    }

    /// True when some route takes every call that reaches the endpoint.
    pub fn has_catch_all(&self) -> bool {
        self.routes.iter().any(|r| condition(r.route).is_none())
    }
}

/// The target endpoint that keeps `kept` before the path suffix.
pub fn target_name(kept: &str) -> String {
    match kept.trim_matches('/') {
        "" => "default".to_string(),
        _ => format!("keep-{}", endpoint_name(kept)),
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

fn route_paths(route: &Route) -> Vec<String> {
    match route.paths.is_empty() {
        true => vec!["/".to_string()],
        false => route.paths.iter().map(|p| normalized(p)).collect(),
    }
}

/// True when `prefix` is a whole-segment prefix of `path`.
fn starts(path: &str, prefix: &str) -> bool {
    prefix == "/" || path == prefix || path.starts_with(&format!("{prefix}/"))
}

/// The routes a call under `base` may take, longest prefix first, then
/// the most specific.
fn reached<'a>(api: &'a Api, base: &str) -> Vec<Reached<'a>> {
    let mut found: Vec<Reached> = Vec::new();
    for route in &api.routes {
        let prefixes = route_paths(route).into_iter().filter(|p| starts(base, p));
        let longest = prefixes.max_by_key(String::len);
        if let Some(prefix) = longest {
            found.push(Reached { route, prefix });
        }
    }
    found.sort_by_key(|r| std::cmp::Reverse((r.prefix.len(), specificity(r.route))));
    found
}

/// The proxy endpoints of an API, in the order of their first route.
pub fn endpoints(api: &Api) -> Vec<Endpoint<'_>> {
    let mut bases: Vec<String> = Vec::new();
    for path in api.routes.iter().flat_map(route_paths) {
        if !bases.contains(&path) {
            bases.push(path);
        }
    }
    let single = bases.len() == 1;
    let endpoint = |base: String| Endpoint {
        name: if single {
            "default".into()
        } else {
            endpoint_name(&base)
        },
        routes: reached(api, &base),
        base_path: base,
    };
    bases.into_iter().map(endpoint).collect()
}

fn specificity(route: &Route) -> (Vec<u8>, usize) {
    let rest = usize::from(!route.methods.is_empty())
        + usize::from(!route.hosts.is_empty())
        + route.headers.len();
    (pattern_rank(route), rest)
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

/// The flow condition of a route: its path pattern, verbs, hosts and
/// headers. `None` when the route takes every call that reaches its
/// endpoint.
pub fn condition(route: &Route) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(pattern) = &route.pattern {
        parts.push(pattern_condition(pattern));
    }
    if !route.methods.is_empty() {
        parts.push(any_of("request.verb", &route.methods, "="));
    }
    if !route.hosts.is_empty() {
        let patterns: Vec<String> = route.hosts.iter().map(|h| host_pattern(h)).collect();
        parts.push(any_of("request.header.host", &patterns, "~~"));
    }
    for (name, regex) in &route.headers {
        parts.push(format!("(request.header.{name} ~~ \"{regex}\")"));
    }
    (!parts.is_empty()).then(|| parts.join(" and "))
}
