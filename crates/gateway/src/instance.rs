//! One running gateway: stores, the snapshot kept current by the change
//! feed, the traffic listener and the management API.

use crate::bootstrap;
use crate::config::GatewayConfig;
use gw_control::{BuildCheck, StoreLoader};
use gw_core::ports::SystemClock;
use gw_core::PolicyRegistry;
use gw_mgmt::MgmtState;
use gw_runtime::{
    observe::StdoutSink, AccessLog, DeploymentBuilder, FeedSubscriber, Gateway, HyperClient, Ports,
    ServerHandle,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

pub struct Instance {
    pub traffic: SocketAddr,
    pub management: SocketAddr,
    server: ServerHandle,
    tasks: Vec<JoinHandle<()>>,
}

fn builder(config: &GatewayConfig, stores: &gw_store::Stores) -> DeploymentBuilder {
    let mut registry = PolicyRegistry::default();
    gw_policies::register_all(&mut registry);
    let ports = Ports {
        entities: stores.entities.clone(),
        counters: stores.counters.clone(),
        cache: stores.cache.clone(),
        clock: Arc::new(SystemClock),
        http: Arc::new(HyperClient::new()),
    };
    let builder = DeploymentBuilder::new(registry, ports);
    match config.access_log {
        true => builder.with_observer(Arc::new(AccessLog::new(Arc::new(StdoutSink)))),
        false => builder,
    }
}

fn tls(config: &GatewayConfig) -> Result<Option<tokio_rustls::TlsAcceptor>, String> {
    let Some(tls) = &config.traffic.tls else {
        return Ok(None);
    };
    let read = |path: &std::path::Path| {
        std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
    };
    gw_runtime::tls_acceptor(&read(&tls.cert)?, &read(&tls.key)?).map(Some)
}

fn text<E: std::fmt::Display>(error: E) -> String {
    error.to_string()
}

async fn bind(addr: std::net::SocketAddr, what: &str) -> Result<TcpListener, String> {
    TcpListener::bind(addr)
        .await
        .map_err(|e| format!("{what} {addr}: {e}"))
}

impl Instance {
    /// Load the first snapshot, then accept traffic and management calls.
    pub async fn start(config: &GatewayConfig) -> Result<Instance, String> {
        let stores = config
            .store
            .build(Arc::new(SystemClock))
            .await
            .map_err(text)?;
        bootstrap::apply(config, stores.entities.as_ref())
            .await
            .map_err(text)?;
        let (entities, blobs) = (stores.entities.clone(), stores.blobs.clone());
        let loader = Arc::new(StoreLoader::new(
            &config.organization,
            entities.clone(),
            blobs.clone(),
        ));
        let builder = Arc::new(builder(config, &stores));
        let changes = stores.feed.subscribe().await.map_err(text)?;
        let subscriber = FeedSubscriber::bootstrap(loader.clone(), builder.clone());
        let subscriber = subscriber.await.map_err(text)?;
        let gateway = Arc::new(Gateway::new(subscriber.handle()));
        let mut tasks = vec![tokio::spawn(subscriber.follow(changes))];
        let traffic = bind(config.traffic.listen, "traffic").await?;
        let server = gw_runtime::serve(traffic, gateway, tls(config)?);
        let token = config.admin_token()?;
        let state = MgmtState::new(&config.organization, entities, blobs, &token);
        let state = state.with_deploy_check(Arc::new(BuildCheck::new(loader, builder)));
        let management = bind(config.management.listen, "management").await?;
        let management_addr = management.local_addr().map_err(text)?;
        tasks.push(gw_mgmt::serve(management, state));
        Ok(Instance {
            traffic: server.addr,
            management: management_addr,
            server,
            tasks,
        })
    }

    pub fn stop(self) {
        self.server.shutdown();
        self.tasks.iter().for_each(JoinHandle::abort);
    }
}
