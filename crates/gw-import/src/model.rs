//! The neutral model every reader produces and the emitter reads: APIs
//! with their routes and upstream, consumers, and plugins with their
//! scope. Nothing here is specific to one source gateway.

use crate::emit::config::Record;
use serde_json::Value;

/// One source gateway's export, read.
#[derive(Debug, Default, Clone)]
pub struct Export {
    pub apis: Vec<Api>,
    pub consumers: Vec<Consumer>,
    /// Every plugin of the export, whatever its scope, in source order.
    pub plugins: Vec<Plugin>,
    /// Configuration records the reader found (API products, developers,
    /// apps and keys), written beside the jumps' records.
    pub records: Vec<Record>,
}

/// One API: becomes one API proxy.
#[derive(Debug, Clone)]
pub struct Api {
    pub name: String,
    pub routes: Vec<Route>,
    pub upstream: Upstream,
    /// `<HTTPTargetConnection>` properties, such as `connect.timeout.millis`.
    pub properties: Vec<(String, String)>,
}

/// One way into an API: becomes a conditional flow.
#[derive(Debug, Clone, Default)]
pub struct Route {
    pub name: String,
    /// Literal path prefixes; empty means every path.
    pub paths: Vec<String>,
    /// Upper-case HTTP verbs; empty means every verb.
    pub methods: Vec<String>,
    pub hosts: Vec<String>,
    /// Request headers the route requires: the name, and a regular
    /// expression the whole value must match.
    pub headers: Vec<(String, String)>,
    /// Whether the matched path prefix is removed before the upstream call.
    pub strip_path: bool,
    /// An Apigee path pattern the path after the base path must match
    /// (`/orders/{id}`, `/files/**`); `None` takes any path.
    pub pattern: Option<String>,
    /// Where the route's calls go.
    pub destination: Destination,
}

/// Where one route's calls go.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Destination {
    /// The API's upstream.
    #[default]
    Upstream,
    /// A URL of the route's own; the path after the route's prefix and
    /// the query string follow it, as they follow the upstream's.
    Url(String),
    /// A whole URL built when the call is made, query included: `{name}`
    /// is the path parameter `name` of the route's pattern. Nothing
    /// follows it: neither the path after the base path nor the request's
    /// query string.
    Template(String),
    /// Nowhere: the route's own policies answer the call.
    Answered,
}

/// Where an API's calls go.
#[derive(Debug, Clone)]
pub enum Upstream {
    /// One URL, path included.
    Url(String),
    /// Several servers behind a load balancer.
    Servers(Servers),
}

#[derive(Debug, Clone)]
pub struct Servers {
    /// The upstream's name; target servers are named after it.
    pub name: String,
    pub tls: bool,
    /// The path every call starts with (`/` when none).
    pub path: String,
    pub algorithm: Algorithm,
    pub servers: Vec<Server>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    pub host: String,
    pub port: u16,
    pub weight: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    RoundRobin,
    Weighted,
    LeastConnections,
}

/// A consumer of the APIs: becomes a developer and an app.
#[derive(Debug, Clone, Default)]
pub struct Consumer {
    pub name: String,
    /// API key values. Secrets: written to the config files only.
    pub keys: Vec<String>,
    pub groups: Vec<String>,
}

/// Where a plugin applies.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    /// Every API.
    Global,
    /// One API, by name.
    Api(String),
    /// One route of one API: `(api, route)`.
    Route(String, String),
}

/// One plugin (or policy, or authorizer) of the source, untranslated.
#[derive(Debug, Clone)]
pub struct Plugin {
    /// The plugin's name in the source, such as `key-auth`.
    pub name: String,
    pub scope: Scope,
    /// Set when the plugin applies to one consumer only.
    pub consumer: Option<String>,
    pub config: Value,
    /// The source's own order; lower runs first within a stage.
    pub order: i64,
    /// How the report names it, in the source's words:
    /// ``plugin `cors` (route `get-order`)``.
    pub label: String,
}
