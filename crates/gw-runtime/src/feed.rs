//! Keeps the deployment current: listens to the change feed, reloads the
//! spec through a loader and swaps a freshly built snapshot in.

use crate::deployment::{DeploymentBuilder, DeploymentHandle, Rebuild};
use crate::spec::DeploymentSpec;
use async_trait::async_trait;
use gw_core::ports::{Change, ChangeFeed, ChangeStream, EntityKind, StoreResult};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("could not load the deployment: {0}")]
pub struct LoadError(pub String);

/// Produces the spec from the stores. The bundle loader implements it.
#[async_trait]
pub trait SnapshotLoader: Send + Sync {
    async fn load_all(&self) -> Result<DeploymentSpec, LoadError>;

    /// Bring `spec` up to date after one change. The default reloads
    /// everything; a loader may reload only the affected record.
    async fn apply(&self, spec: &mut DeploymentSpec, _change: &Change) -> Result<(), LoadError> {
        *spec = self.load_all().await?;
        Ok(())
    }

    /// As [`apply`](Self::apply), and say how much of the deployment the
    /// change touched, so the rest keeps its compiled form. The default
    /// asks for everything to be rebuilt.
    async fn apply_scoped(
        &self,
        spec: &mut DeploymentSpec,
        change: &Change,
    ) -> Result<Rebuild, LoadError> {
        self.apply(spec, change).await?;
        Ok(Rebuild::Everything)
    }
}

/// Changes to API consumers (keys, apps, tokens) do not alter the snapshot.
fn affects_snapshot(change: &Change) -> bool {
    use EntityKind::*;
    let kind = match change {
        Change::Resync => return true,
        Change::Put { key, .. } | Change::Delete { key } => key.kind,
    };
    matches!(
        kind,
        ApiProxy
            | ProxyRevision
            | SharedFlow
            | SharedFlowRevision
            | Deployment
            | TargetServer
            | FlowHook
            | Reference
            | Keystore
            | EnvGroup
            | EnvGroupAttachment
            | Environment
    )
}

pub struct FeedSubscriber {
    loader: Arc<dyn SnapshotLoader>,
    builder: Arc<DeploymentBuilder>,
    handle: Arc<DeploymentHandle>,
    spec: DeploymentSpec,
    last_error: Arc<Mutex<Option<String>>>,
    applied: Arc<AtomicU64>,
}

impl FeedSubscriber {
    /// Load and build the first snapshot. An instance should accept
    /// traffic only once this has returned.
    pub async fn bootstrap(
        loader: Arc<dyn SnapshotLoader>,
        builder: Arc<DeploymentBuilder>,
    ) -> Result<FeedSubscriber, LoadError> {
        let spec = loader.load_all().await?;
        let deployment = builder
            .build(&spec)
            .await
            .map_err(|e| LoadError(e.to_string()))?;
        Ok(FeedSubscriber {
            loader,
            builder,
            handle: Arc::new(DeploymentHandle::new(deployment)),
            spec,
            last_error: Arc::default(),
            applied: Arc::default(),
        })
    }

    pub fn handle(&self) -> Arc<DeploymentHandle> {
        self.handle.clone()
    }

    /// Why the latest reload failed, if it did. The snapshot from before
    /// the failure stays in service.
    pub fn last_error(&self) -> Arc<Mutex<Option<String>>> {
        self.last_error.clone()
    }

    /// How many changes `follow` has finished handling, whether or not
    /// they affected the snapshot. Tests wait on it to know a change made
    /// through the management API is in service.
    pub fn applied(&self) -> Arc<AtomicU64> {
        self.applied.clone()
    }

    /// Apply one change: reload, rebuild, swap. `Resync` reloads everything.
    pub async fn on_change(&mut self, change: &Change) -> Result<(), LoadError> {
        if !affects_snapshot(change) {
            return Ok(());
        }
        let mut spec = self.spec.clone();
        let scope = match change {
            Change::Resync => {
                spec = self.loader.load_all().await?;
                Rebuild::Everything
            }
            other => self.loader.apply_scoped(&mut spec, other).await?,
        };
        let previous = self.handle.load();
        let built = self.builder.rebuild(&spec, &previous, &scope).await;
        self.handle
            .swap(built.map_err(|e| LoadError(e.to_string()))?);
        self.spec = spec;
        Ok(())
    }

    /// Follow the feed until it closes.
    pub async fn run(self, feed: &dyn ChangeFeed) -> StoreResult<()> {
        self.follow(feed.subscribe().await?).await;
        Ok(())
    }

    /// Follow a stream subscribed earlier. Subscribing before
    /// [`bootstrap`](Self::bootstrap) means no change made while the first
    /// snapshot loads is missed.
    pub async fn follow(mut self, mut changes: Box<dyn ChangeStream>) {
        while let Some(change) = changes.next().await {
            let outcome = self.on_change(&change).await;
            *self.last_error.lock().unwrap() = outcome.err().map(|e| e.to_string());
            self.applied.fetch_add(1, Ordering::SeqCst);
        }
    }
}
