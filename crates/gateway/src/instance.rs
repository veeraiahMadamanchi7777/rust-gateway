//! One running gateway: stores, the snapshot kept current by the change
//! feed, the traffic listener and the management API.

use crate::bootstrap;
use crate::config::GatewayConfig;
use crate::progress::FeedProgress;
use crate::wiring::Wiring;
use gw_control::{BuildCheck, StoreLoader};
use gw_core::PolicyRegistry;
use gw_mgmt::MgmtState;
use gw_runtime::{
    observe::StdoutSink, AccessLog, DeploymentBuilder, FeedSubscriber, Gateway, Ports, ServerHandle,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

pub struct Instance {
    pub traffic: SocketAddr,
    pub management: SocketAddr,
    /// How far this instance has followed the change feed.
    pub progress: FeedProgress,
    /// The loader behind the snapshot.
    pub loader: Arc<StoreLoader>,
    /// The record store, for tests that write records the management
    /// API does not serve yet.
    pub entities: Arc<dyn gw_core::ports::EntityStore>,
    server: ServerHandle,
    tasks: Vec<JoinHandle<()>>,
}

fn builder(config: &GatewayConfig, stores: &gw_store::Stores, wiring: Wiring) -> DeploymentBuilder {
    let mut registry = PolicyRegistry::default();
    gw_policies::register_all(&mut registry);
    let ports = Ports {
        entities: stores.entities.clone(),
        counters: stores.counters.clone(),
        cache: stores.cache.clone(),
        clock: wiring.clock,
        http: wiring.http,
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

/// The management API's state: the stores, the admin token, and the trial
/// build that refuses a deployment which could not run.
fn management_state(
    config: &GatewayConfig,
    stores: &gw_store::Stores,
    check: Arc<BuildCheck>,
) -> Result<MgmtState, String> {
    let token = config.admin_token()?;
    let (entities, blobs) = (stores.entities.clone(), stores.blobs.clone());
    let state = MgmtState::new(&config.organization, entities, blobs, &token);
    Ok(state
        .with_cache(stores.cache.clone())
        .with_deploy_check(check))
}

impl Instance {
    /// Load the first snapshot, then accept traffic and management calls.
    pub async fn start(config: &GatewayConfig) -> Result<Instance, String> {
        Instance::start_with(config, Wiring::default()).await
    }

    /// As [`start`](Self::start), with the clock and the outbound HTTP
    /// client chosen by the caller.
    pub async fn start_with(config: &GatewayConfig, wiring: Wiring) -> Result<Instance, String> {
        let clock = wiring.clock.clone();
        let stores = config.store.build(clock).await.map_err(text)?;
        bootstrap::apply(config, stores.entities.as_ref())
            .await
            .map_err(text)?;
        let (entities, blobs) = (stores.entities.clone(), stores.blobs.clone());
        let loader = Arc::new(StoreLoader::new(
            &config.organization,
            entities.clone(),
            blobs.clone(),
        ));
        let builder = Arc::new(builder(config, &stores, wiring));
        let changes = stores.feed.subscribe().await.map_err(text)?;
        let changes = config.version_check(changes, entities.clone());
        let subscriber = FeedSubscriber::bootstrap(loader.clone(), builder.clone());
        let subscriber = subscriber.await.map_err(text)?;
        let gateway = Arc::new(Gateway::new(subscriber.handle()));
        let progress = FeedProgress::new(subscriber.applied());
        let counted = progress.count(stores.feed.subscribe().await.map_err(text)?);
        let mut tasks = vec![counted, tokio::spawn(subscriber.follow(changes))];
        let kvm_changes = stores.feed.subscribe().await.map_err(text)?;
        tasks.push(crate::kvm_feed::follow(kvm_changes, stores.cache.clone()));
        let traffic = bind(config.traffic.listen, "traffic").await?;
        let server = gw_runtime::serve(traffic, gateway, tls(config)?);
        let check = Arc::new(BuildCheck::new(loader.clone(), builder));
        let state = management_state(config, &stores, check)?;
        let management = bind(config.management.listen, "management").await?;
        let management_addr = management.local_addr().map_err(text)?;
        tasks.push(gw_mgmt::serve(management, state));
        Ok(Instance {
            traffic: server.addr,
            management: management_addr,
            progress,
            loader,
            entities: stores.entities.clone(),
            server,
            tasks,
        })
    }

    /// Stop accepting traffic, let the requests in flight finish for up
    /// to `grace`, then close what is left and stop the background work.
    pub async fn shutdown(&self, grace: std::time::Duration) {
        self.server.shutdown_gracefully(grace).await;
        self.tasks.iter().for_each(JoinHandle::abort);
    }

    pub fn stop(self) {
        self.server.shutdown();
        self.tasks.iter().for_each(JoinHandle::abort);
    }
}
