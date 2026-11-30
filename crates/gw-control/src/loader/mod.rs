//! [`StoreLoader`]: the `SnapshotLoader` that reads the control-plane
//! records from the `EntityStore` and the bundle zips from the
//! `BlobStore`. Consumer records (keys, apps, products) are not part of
//! the snapshot: the policies read them live.
//!
//! A change to one record reads that record again and nothing else
//! (`apply.rs`); parsed bundles are kept by revision (`cache.rs`).

mod apply;
mod bundles;
mod cache;
mod groups;
mod hooks;

pub(crate) use bundles::put_in;

use crate::records::Environment;
use async_trait::async_trait;
use gw_core::ports::{BlobStore, Change, EntityKey, EntityKind, EntityStore, Scope, StoreError};
use gw_runtime::{DeploymentSpec, EnvironmentSpec, LoadError, Rebuild, SnapshotLoader};
use serde::de::DeserializeOwned;
use std::sync::Arc;

pub struct StoreLoader {
    org: String,
    entities: Arc<dyn EntityStore>,
    blobs: Arc<dyn BlobStore>,
    cache: cache::BundleCache,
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
            cache: Default::default(),
        }
    }

    /// How many bundle archives this loader has unzipped and parsed.
    pub fn bundles_parsed(&self) -> u64 {
        self.cache.parsed()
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

    /// One record, decoded; `None` when it does not exist.
    pub(crate) async fn one<T: DeserializeOwned>(
        &self,
        key: &EntityKey,
    ) -> Result<Option<T>, LoadError> {
        let Some(record) = self.entities.get(key).await.map_err(store_error)? else {
            return Ok(None);
        };
        let decoded = serde_json::from_value(record.body);
        let decoded = decoded.map_err(|e| LoadError(format!("{:?} {}: {e}", key.kind, key.name)));
        decoded.map(Some)
    }

    async fn environment_names(&self) -> Result<Vec<String>, LoadError> {
        let envs = self.list::<Environment>(&Scope::Organization, EntityKind::Environment);
        let mut names: Vec<String> = envs.await?.into_iter().map(|(name, _)| name).collect();
        names.sort();
        Ok(names)
    }

    async fn environment(&self, name: &str) -> Result<EnvironmentSpec, LoadError> {
        let mut env = EnvironmentSpec {
            name: name.to_string(),
            flow_hooks: self.flow_hooks(name).await?,
            ..Default::default()
        };
        self.deployed(&mut env).await?;
        Ok(env)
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

    async fn apply(&self, spec: &mut DeploymentSpec, change: &Change) -> Result<(), LoadError> {
        self.apply_change(spec, change).await.map(|_| ())
    }

    async fn apply_scoped(
        &self,
        spec: &mut DeploymentSpec,
        change: &Change,
    ) -> Result<Rebuild, LoadError> {
        self.apply_change(spec, change).await
    }
}
