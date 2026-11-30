//! [`StoreLoader`]: the `SnapshotLoader` that reads the control-plane
//! records from the `EntityStore` and the bundle zips from the
//! `BlobStore`. Consumer records (keys, apps, products) are not part of
//! the snapshot: the policies read them live.

mod bundles;
mod groups;
mod hooks;

use crate::records::Environment;
use async_trait::async_trait;
use gw_core::ports::{BlobStore, EntityKind, EntityStore, Scope, StoreError};
use gw_runtime::{DeploymentSpec, EnvironmentSpec, LoadError, SnapshotLoader};
use serde::de::DeserializeOwned;
use std::sync::Arc;

pub struct StoreLoader {
    org: String,
    entities: Arc<dyn EntityStore>,
    blobs: Arc<dyn BlobStore>,
}

pub(crate) fn store_error(e: StoreError) -> LoadError {
    LoadError(format!("could not read the store: {e}"))
}

impl StoreLoader {
    pub fn new(org: &str, entities: Arc<dyn EntityStore>, blobs: Arc<dyn BlobStore>) -> Self {
        StoreLoader {
            org: org.to_string(),
            entities,
            blobs,
        }
    }

    /// Every record of a kind in a scope, decoded; `(name, body)` pairs.
    pub(crate) async fn list<T: DeserializeOwned>(
        &self,
        scope: &Scope,
        kind: EntityKind,
    ) -> Result<Vec<(String, T)>, LoadError> {
        let records = self.entities.list(&self.org, scope, kind).await;
        let mut out = Vec::new();
        for record in records.map_err(store_error)? {
            let decoded = serde_json::from_value(record.body)
                .map_err(|e| LoadError(format!("{kind:?} {}: {e}", record.key.name)))?;
            out.push((record.key.name, decoded));
        }
        Ok(out)
    }

    async fn environment_names(&self) -> Result<Vec<String>, LoadError> {
        let envs = self.list::<Environment>(&Scope::Organization, EntityKind::Environment);
        let mut names: Vec<String> = envs.await?.into_iter().map(|(name, _)| name).collect();
        names.sort();
        Ok(names)
    }

    async fn environment(&self, name: &str) -> Result<EnvironmentSpec, LoadError> {
        let (proxies, shared_flows) = self.deployed(name).await?;
        Ok(EnvironmentSpec {
            name: name.to_string(),
            proxies,
            shared_flows,
            flow_hooks: self.flow_hooks(name).await?,
        })
    }
}

#[async_trait]
impl SnapshotLoader for StoreLoader {
    async fn load_all(&self) -> Result<DeploymentSpec, LoadError> {
        let names = self.environment_names().await?;
        let mut environments = Vec::new();
        for name in &names {
            environments.push(self.environment(name).await?);
        }
        Ok(DeploymentSpec {
            organization: self.org.clone(),
            env_groups: self.env_groups(&names).await?,
            environments,
        })
    }
}
