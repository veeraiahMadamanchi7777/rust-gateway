//! The immutable deployment snapshot and the handle that swaps it.

mod builder;
mod compile;
pub mod compiled;
mod env_settings;
mod policies;
pub mod proxy_properties;
mod rebuild;

pub use builder::{DeploymentBuilder, Ports};
pub use rebuild::Rebuild;

use crate::router::{Matched, Router};
use crate::spec::FlowHooks;
use arc_swap::ArcSwap;
use compiled::{CompiledProxy, CompiledStep};
use gw_core::{FlowObserver, MessageContext, Services};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Code the wiring runs on every response just before it is sent, error
/// responses included (the gateway adds the CORS headers this way).
pub type ResponseHook = Arc<dyn Fn(&mut MessageContext) + Send + Sync>;

/// Everything deployed to one environment, ready to serve requests.
pub struct Environment {
    pub organization: String,
    pub name: String,
    pub services: Arc<Services>,
    pub proxies: Vec<Arc<CompiledProxy>>,
    pub shared_flows: BTreeMap<String, Vec<CompiledStep>>,
    pub hooks: FlowHooks,
    pub observer: Arc<dyn FlowObserver>,
    /// Runs on every response just before it is sent.
    pub response_hook: ResponseHook,
    /// The keystores, truststores and references `<SSLInfo>` names.
    pub tls: Arc<gw_domain::entities::TlsStores>,
    /// `features.SSLInfo.Enforce` of the environment, when set.
    pub ssl_enforce: Option<bool>,
}

/// One consistent view of every environment. Never changed after it is
/// built; a new deployment replaces it as a whole.
pub struct Deployment {
    pub organization: String,
    pub(crate) router: Router,
    pub(crate) environments: BTreeMap<String, Arc<Environment>>,
}

impl Deployment {
    /// The proxy endpoint that serves `path` on `host`, if any.
    pub fn route(&self, host: &str, path: &str) -> Option<Matched> {
        self.router.find(host, path)
    }

    pub fn environment(&self, name: &str) -> Option<&Arc<Environment>> {
        self.environments.get(name)
    }
}

/// Holds the deployment in service. Requests load it without locking and
/// keep the snapshot they started with while a new one is swapped in.
pub struct DeploymentHandle(ArcSwap<Deployment>);

impl DeploymentHandle {
    pub fn new(deployment: Deployment) -> Self {
        DeploymentHandle(ArcSwap::from_pointee(deployment))
    }

    pub fn load(&self) -> Arc<Deployment> {
        self.0.load_full()
    }

    pub fn swap(&self, deployment: Deployment) {
        self.0.store(Arc::new(deployment));
    }
}

impl Environment {
    /// Route a path among this environment's own proxies (proxy chaining).
    pub fn route_local(self: &Arc<Self>, path: &str) -> Option<Matched> {
        let endpoints = self
            .proxies
            .iter()
            .flat_map(|proxy| (0..proxy.proxy_endpoints.len()).map(move |index| (proxy, index)));
        let matching = endpoints.filter_map(|(proxy, index)| {
            let pattern = &proxy.proxy_endpoints[index].pattern;
            Some((proxy, index, pattern.suffix(path)?, pattern.rank()))
        });
        let (proxy, endpoint, suffix, _) = matching.max_by_key(|found| found.3)?;
        Some(Matched {
            env: self.clone(),
            proxy: proxy.clone(),
            endpoint,
            suffix: suffix.to_string(),
        })
    }
}
