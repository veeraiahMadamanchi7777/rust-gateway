//! Trying a deployment before it is recorded, so that a revision that
//! cannot be built is refused at deploy time instead of stopping every
//! instance from reloading.

use crate::records::BundleType;
use crate::StoreLoader;
use async_trait::async_trait;
use gw_runtime::{DeploymentBuilder, SnapshotLoader};
use std::sync::Arc;

/// Called by the management API before it records a deployment.
#[async_trait]
pub trait DeployCheck: Send + Sync {
    async fn check(
        &self,
        env: &str,
        kind: BundleType,
        name: &str,
        revision: &str,
    ) -> Result<(), String>;
}

/// Builds the whole organization as it would be with the new revision.
pub struct BuildCheck {
    loader: Arc<StoreLoader>,
    builder: Arc<DeploymentBuilder>,
}

impl BuildCheck {
    pub fn new(loader: Arc<StoreLoader>, builder: Arc<DeploymentBuilder>) -> Self {
        BuildCheck { loader, builder }
    }
}

#[async_trait]
impl DeployCheck for BuildCheck {
    async fn check(
        &self,
        env: &str,
        kind: BundleType,
        name: &str,
        rev: &str,
    ) -> Result<(), String> {
        let mut spec = self.loader.load_all().await.map_err(|e| e.to_string())?;
        let content = self.loader.content(kind, name, rev).await;
        let content = content.map_err(|e| e.to_string())?;
        let target = spec.environments.iter_mut().find(|e| e.name == env);
        let target = target.ok_or_else(|| format!("environment {env} is not loaded"))?;
        crate::loader::put_in(target, content, name, rev);
        self.builder
            .build(&spec)
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}
