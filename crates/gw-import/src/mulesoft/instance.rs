//! One MuleSoft API instance (a Flex `ApiInstance` or an API Manager
//! API) and the proxies it becomes. The neutral model has one upstream
//! per API, so an instance becomes one proxy per path prefix and
//! upstream: its first proxy is named after the instance, the others
//! after the instance and their service or path. A policy rule that
//! selects a path under a proxy splits that path off into a proxy of its
//! own, with the same routes and the matching upstream path.

use super::paths::join;
use super::rules::Rule;
use super::upstreams::{extended, same, slug, under};
use crate::model::{Api, Route, Upstream};

pub struct Instance {
    pub name: String,
    /// The listener's path: `/` or `/orders`.
    pub base: String,
    pub apis: Vec<Api>,
}

/// A way into an instance, as a route rule describes it.
pub struct Way {
    pub service: String,
    /// After the listener's path.
    pub path: String,
    pub upstream: Upstream,
    pub methods: Vec<String>,
    pub hosts: Vec<String>,
    pub headers: Vec<(String, String)>,
    /// Only the path itself, nothing under it (`/checkout()`).
    pub exact: bool,
}

/// The path every route of a proxy of this kit takes.
pub fn base_of(api: &Api) -> &str {
    let first = api.routes.first().and_then(|r| r.paths.first());
    first.map_or("/", String::as_str)
}

impl Instance {
    pub fn new(name: &str, base: &str) -> Instance {
        Instance {
            name: name.into(),
            base: join(base, ""),
            apis: Vec::new(),
        }
    }

    fn fresh(&self, wanted: String) -> String {
        let taken = |name: &String| self.apis.iter().any(|a| a.name == *name);
        let mut name = wanted.clone();
        let mut n = 1;
        while taken(&name) {
            n += 1;
            name = format!("{wanted}-{n}");
        }
        name
    }

    fn proxy_for(&mut self, path: &str, way: &Way) -> Result<usize, String> {
        match self.apis.iter().position(|a| base_of(a) == path) {
            Some(i) if same(&self.apis[i].upstream, &way.upstream) => Ok(i),
            Some(_) => Err(format!("the path `{path}` already goes to another service")),
            None => {
                let name = match self.apis.is_empty() {
                    true => self.name.clone(),
                    false => self.fresh(format!("{}-{}", self.name, way.service)),
                };
                let upstream = way.upstream.clone();
                let (routes, properties) = (Vec::new(), Vec::new());
                let api = Api {
                    name,
                    routes,
                    upstream,
                    properties,
                };
                self.apis.push(api);
                Ok(self.apis.len() - 1)
            }
        }
    }

    /// Add a route rule's way in.
    pub fn add(&mut self, way: Way) -> Result<(), String> {
        let path = join(&self.base, &way.path);
        let index = self.proxy_for(&path, &way)?;
        let api = &mut self.apis[index];
        let taken = |name: &String| api.routes.iter().any(|r| r.name == *name);
        let mut name = way.service.clone();
        let mut n = 1;
        while taken(&name) {
            n += 1;
            name = format!("{}-{n}", way.service);
        }
        api.routes.push(Route {
            name,
            paths: vec![path],
            methods: way.methods,
            hosts: way.hosts,
            headers: way.headers,
            strip_path: true,
            pattern: way.exact.then(|| "/".to_string()),
            ..Route::default()
        });
        Ok(())
    }

    /// The proxy that takes exactly the calls under `relative` (after
    /// the listener's path), split off the proxy that takes them now.
    /// `None` when no route of the instance takes them.
    pub fn proxy_under(&mut self, relative: &str) -> Option<String> {
        let path = join(&self.base, relative);
        if let Some(api) = self.apis.iter().find(|a| base_of(a) == path) {
            return Some(api.name.clone());
        }
        let parents = self.apis.iter().filter(|a| under(&path, base_of(a)));
        let parent = parents.max_by_key(|a| base_of(a).len())?;
        let rest = match base_of(parent) {
            "/" => path.clone(),
            base => path[base.len()..].to_string(),
        };
        let mut api = parent.clone();
        api.name = self.fresh(format!("{}{}", parent.name, slug(&rest)));
        api.upstream = extended(&parent.upstream, &rest);
        api.routes
            .iter_mut()
            .for_each(|r| r.paths = vec![path.clone()]);
        let name = api.name.clone();
        self.apis.push(api);
        Some(name)
    }

    /// The route of proxy `api` that takes the calls the rule's verbs,
    /// hosts and headers select: an existing one, or one added beside its
    /// route that takes every call.
    pub fn route_for(&mut self, api: &str, rule: &Rule) -> Result<String, String> {
        let api = self.apis.iter_mut().find(|a| a.name == api);
        let api = api.expect("a proxy of the instance");
        let selects = |r: &Route, m: &[String], h: &[String], x: &[(String, String)]| {
            r.methods == m && r.hosts == h && r.headers == x
        };
        let same = api
            .routes
            .iter()
            .find(|r| selects(r, &rule.methods, &rule.hosts, &rule.headers));
        if let Some(route) = same {
            return Ok(route.name.clone());
        }
        let every = api.routes.iter().find(|r| selects(r, &[], &[], &[]));
        let reason = "the rule narrows a route that already selects by method, host or header";
        let every = every.ok_or(reason)?;
        let mut words = vec![every.name.clone()];
        words.extend(rule.methods.iter().map(|m| m.to_lowercase()));
        words.extend(rule.hosts.iter().map(|_| "host".to_string()));
        words.extend(rule.headers.iter().map(|(h, _)| h.clone()));
        let route = Route {
            name: words.join("-"),
            methods: rule.methods.clone(),
            hosts: rule.hosts.clone(),
            headers: rule.headers.clone(),
            ..every.clone()
        };
        let name = route.name.clone();
        api.routes.push(route);
        Ok(name)
    }
}
