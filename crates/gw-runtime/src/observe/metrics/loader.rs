use super::Metrics;
use crate::deployment::Rebuild;
use crate::feed::{LoadError, SnapshotLoader};
use crate::spec::DeploymentSpec;
use async_trait::async_trait;
use gw_core::ports::Change;
use std::sync::Arc;

/// A snapshot loader that counts every load, and whether it worked.
pub struct CountedLoader {
    inner: Arc<dyn SnapshotLoader>,
    metrics: Arc<Metrics>,
}

impl CountedLoader {
    pub fn new(inner: Arc<dyn SnapshotLoader>, metrics: Arc<Metrics>) -> Self {
        CountedLoader { inner, metrics }
    }
}

#[async_trait]
impl SnapshotLoader for CountedLoader {
    async fn load_all(&self) -> Result<DeploymentSpec, LoadError> {
        let loaded = self.inner.load_all().await;
        self.metrics.reload(loaded.is_ok());
        loaded
    }

    async fn apply_scoped(
        &self,
        spec: &mut DeploymentSpec,
        change: &Change,
    ) -> Result<Rebuild, LoadError> {
        let applied = self.inner.apply_scoped(spec, change).await;
        self.metrics.reload(applied.is_ok());
        applied
    }
}
