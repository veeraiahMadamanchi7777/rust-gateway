//! Starts a gateway on a random local port for a test.

use super::client::{call, Reply};
use super::fakes::{MemStore, NoCache, NoCounters, NoTokens};
use super::policies::registry;
use gw_bundle::ApiProxy;
use gw_core::ports::SystemClock;
use gw_core::FlowObserver;
use gw_runtime::*;
use std::net::SocketAddr;
use std::sync::Arc;

pub struct Gw {
    pub addr: SocketAddr,
    pub handle: Arc<DeploymentHandle>,
    pub builder: Arc<DeploymentBuilder>,
    pub server: ServerHandle,
}

/// Organization `acme`, environment `test`, reachable on the local host names.
pub fn spec(proxies: Vec<ApiProxy>) -> DeploymentSpec {
    let group = EnvGroup {
        name: "default".to_string(),
        hostnames: vec!["127.0.0.1".to_string(), "localhost".to_string()],
        environments: vec!["test".to_string()],
    };
    let environment = EnvironmentSpec {
        name: "test".to_string(),
        proxies,
        ..Default::default()
    };
    DeploymentSpec {
        organization: "acme".to_string(),
        env_groups: vec![group],
        environments: vec![environment],
    }
}

pub fn builder(store: Arc<MemStore>, observer: Option<Arc<dyn FlowObserver>>) -> DeploymentBuilder {
    let ports = Ports {
        entities: store,
        counters: Arc::new(NoCounters),
        local: Arc::new(gw_core::LocalState::new(Arc::new(NoCounters))),
        cache: Arc::new(NoCache),
        tokens: Arc::new(NoTokens),
        clock: Arc::new(SystemClock),
        http: Arc::new(HyperClient::new()),
    };
    let builder = DeploymentBuilder::new(registry(), ports)
        .with_response_hook(Arc::new(gw_kit::apply_cors_response_headers));
    match observer {
        Some(observer) => builder.with_observer(observer),
        None => builder,
    }
}

pub async fn start(spec: DeploymentSpec) -> Gw {
    start_with(spec, Arc::new(MemStore::default()), None).await
}

pub async fn start_with(
    spec: DeploymentSpec,
    store: Arc<MemStore>,
    observer: Option<Arc<dyn FlowObserver>>,
) -> Gw {
    let builder = Arc::new(builder(store, observer));
    let deployment = builder.build(&spec).await.expect("deployment builds");
    let handle = Arc::new(DeploymentHandle::new(deployment));
    let gateway = Arc::new(Gateway::new(handle.clone()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = serve(listener, gateway, None);
    Gw {
        addr,
        handle,
        builder,
        server,
    }
}

impl Gw {
    pub fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.addr)
    }

    pub async fn get(&self, path: &str) -> Reply {
        call("GET", &self.url(path), &[]).await
    }

    /// Build the spec and swap it in as the live deployment.
    pub async fn deploy(&self, spec: DeploymentSpec) {
        let deployment = self.builder.build(&spec).await.expect("deployment builds");
        self.handle.swap(deployment);
    }
}

/// A gateway serving one proxy at `/lb` whose target is `endpoint`, with
/// target servers `(name, port)` in the store.
pub async fn start_balanced(endpoint: gw_bundle::TargetEndpoint, servers: &[(&str, u16)]) -> Gw {
    let store = Arc::new(MemStore::default());
    for (name, port) in servers {
        store.add_server(name, *port);
    }
    let proxy = super::build::proxy("lb", "/lb").target(endpoint).build();
    start_with(spec(vec![proxy]), store, None).await
}

impl Gw {
    /// The bodies of `count` GET requests to `path`, in order.
    pub async fn bodies(&self, path: &str, count: usize) -> Vec<String> {
        let mut bodies = Vec::new();
        for _ in 0..count {
            bodies.push(self.get(path).await.body);
        }
        bodies
    }
}
