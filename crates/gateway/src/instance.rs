//! One running gateway: stores, the snapshot kept current by the change
//! feed, the traffic listener and the management API.

use crate::bootstrap;
use crate::config::GatewayConfig;
use crate::observability::Observability;
use crate::progress::FeedProgress;
use crate::wiring::Wiring;
use gw_control::{BuildCheck, StoreLoader};
use gw_core::ports::EntityStore;
use gw_domain::entity_cache::EntityCache;
use gw_mgmt::MgmtState;
use gw_runtime::{DeploymentBuilder, FeedSubscriber, Gateway, ServerHandle};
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
    /// Serves the traffic; tests read the deployment in service from it.
    pub gateway: Arc<Gateway>,
    server: ServerHandle,
    tasks: Vec<JoinHandle<()>>,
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

/// Load the first snapshot and follow the change feed: the deployment,
/// the progress tests wait on, the KVM cache and the consumer record cache.
async fn follow_feeds(
    config: &GatewayConfig,
    stores: &gw_store::Stores,
    loader: Arc<dyn gw_runtime::SnapshotLoader>,
    builder: Arc<DeploymentBuilder>,
    records: Arc<EntityCache>,
) -> Result<(Arc<Gateway>, FeedProgress, Vec<JoinHandle<()>>), String> {
    let record_changes = stores.feed.subscribe().await.map_err(text)?;
    let changes = stores.feed.subscribe().await.map_err(text)?;
    let changes = config.version_check(changes, stores.entities.clone());
    let subscriber = FeedSubscriber::bootstrap(loader, builder);
    let subscriber = subscriber.await.map_err(text)?;
    let gateway = Arc::new(Gateway::new(subscriber.handle()));
    let records_applied = Arc::default();
    let progress =
        FeedProgress::new(subscriber.applied()).and_applied(Arc::clone(&records_applied));
    let counted = progress.count(stores.feed.subscribe().await.map_err(text)?);
    let mut tasks = vec![counted, tokio::spawn(subscriber.follow(changes))];
    tasks.push(crate::entity_feed::follow(
        record_changes,
        records,
        records_applied,
    ));
    let kvm_changes = stores.feed.subscribe().await.map_err(text)?;
    tasks.push(crate::kvm_feed::follow(kvm_changes, stores.cache.clone()));
    Ok((gateway, progress, tasks))
}

/// The management API, with `/metrics` outside its token check.
fn serve_management(
    listener: TcpListener,
    state: gw_mgmt::MgmtState,
    observe: &Observability,
) -> JoinHandle<()> {
    let routes = gw_mgmt::router(state).merge(observe.routes());
    tokio::spawn(async move {
        let _ = axum::serve(listener, routes).await;
    })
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
    entities: Arc<dyn EntityStore>,
    check: Arc<BuildCheck>,
) -> Result<MgmtState, String> {
    let token = config.admin_token()?;
    let blobs = stores.blobs.clone();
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
        Instance::start_observed(config, wiring, Observability::default()).await
    }

    /// As [`start_with`](Self::start_with), reporting through `observe`.
    pub async fn start_observed(
        config: &GatewayConfig,
        wiring: Wiring,
        observe: Observability,
    ) -> Result<Instance, String> {
        let clock = wiring.clock.clone();
        let stores = config.store.build(clock.clone()).await.map_err(text)?;
        bootstrap::apply(config, stores.entities.as_ref())
            .await
            .map_err(text)?;
        let (entities, blobs) = (stores.entities.clone(), stores.blobs.clone());
        let loader = Arc::new(StoreLoader::new(
            &config.organization,
            entities.clone(),
            blobs.clone(),
        ));
        let (records, writes) = crate::policy_ports::records(config, &stores, &wiring);
        let builder = Arc::new(crate::policy_ports::builder(
            config, &stores, wiring, &observe, &records,
        ));
        let counted = observe.loader(loader.clone());
        let feeds = follow_feeds(config, &stores, counted, builder.clone(), records);
        let (gateway, progress, mut tasks) = feeds.await?;
        let traffic = bind(config.traffic.listen, "traffic").await?;
        let server = gw_runtime::serve(traffic, gateway.clone(), tls(config)?);
        let check = Arc::new(BuildCheck::new(loader.clone(), builder));
        let state = management_state(config, &stores, writes.clone(), check)?;
        let state = state.with_trace(observe.trace.clone()).with_clock(clock);
        let management = bind(config.management.listen, "management").await?;
        let management_addr = management.local_addr().map_err(text)?;
        tasks.push(serve_management(management, state, &observe));
        Ok(Instance {
            traffic: server.addr,
            management: management_addr,
            progress,
            loader,
            entities: writes,
            gateway,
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
