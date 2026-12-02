//! The proxies and shared flows deployed to an environment, loaded from
//! the zips of their deployed revisions (through the parse cache).

use super::{store_error, StoreLoader};
use crate::records::{BundleType, Deployment, Revision};
use gw_bundle::{Bundle, BundleContent, ZipSource};
use gw_core::ports::{EntityKey, EntityKind, Record, Scope};
use gw_runtime::{EnvironmentSpec, LoadError};

/// Put `content` into the environment under `name`, replacing whatever
/// was deployed under that name. Bundles stay sorted by name; their
/// policies see the environment's resource files too.
pub(crate) fn put_in(env: &mut EnvironmentSpec, content: BundleContent, name: &str, rev: &str) {
    place(env, content, name, rev);
    super::resources::attach_one(env, name);
}

fn place(env: &mut EnvironmentSpec, content: BundleContent, name: &str, rev: &str) {
    match content {
        BundleContent::Proxy(mut proxy) => {
            (proxy.name, proxy.revision) = (name.to_string(), rev.to_string());
            env.proxies.retain(|p| p.name != name);
            env.proxies.push(proxy);
            env.proxies.sort_by(|a, b| a.name.cmp(&b.name));
        }
        BundleContent::SharedFlow(mut flow) => {
            (flow.name, flow.revision) = (name.to_string(), rev.to_string());
            env.shared_flows.retain(|f| f.name != name);
            env.shared_flows.push(flow);
            env.shared_flows.sort_by(|a, b| a.name.cmp(&b.name));
        }
    }
}

pub(crate) fn take_out(env: &mut EnvironmentSpec, kind: BundleType, name: &str) {
    match kind {
        BundleType::Proxy => env.proxies.retain(|p| p.name != name),
        BundleType::SharedFlow => env.shared_flows.retain(|f| f.name != name),
    }
}

impl StoreLoader {
    /// Fill `env` with everything deployed to it.
    pub(crate) async fn deployed(&self, env: &mut EnvironmentSpec) -> Result<(), LoadError> {
        let scope = Scope::Environment(env.name.clone());
        let deployments = self
            .list::<Deployment>(&scope, EntityKind::Deployment)
            .await?;
        for (record_name, deployment) in deployments {
            let Some((kind, name)) = Deployment::parse_name(&record_name) else {
                continue;
            };
            let content = self.content(kind, name, &deployment.revision).await?;
            put_in(env, content, name, &deployment.revision);
        }
        Ok(())
    }

    async fn revision_record(
        &self,
        kind: BundleType,
        name: &str,
        revision: &str,
    ) -> Result<(Record, Revision), LoadError> {
        let missing = || {
            let collection = kind.collection();
            LoadError(format!(
                "{collection} {name} revision {revision} is missing"
            ))
        };
        let scope = Scope::Proxy(name.to_string());
        let key = EntityKey::new(&self.org, scope, kind.revision_kind(), revision);
        let record = self.entities.get(&key).await.map_err(store_error)?;
        let record = record.ok_or_else(missing)?;
        let decoded: Revision = serde_json::from_value(record.body.clone())
            .map_err(|e| LoadError(format!("{name} revision {revision}: {e}")))?;
        Ok((record, decoded))
    }

    async fn parse(&self, record: &Revision) -> Result<Bundle, LoadError> {
        let (name, revision) = (&record.name, &record.revision);
        let zip = self.blobs.get(&record.bundle).await.map_err(store_error)?;
        let zip = zip.ok_or_else(|| {
            LoadError(format!(
                "the bundle of {name} revision {revision} is missing"
            ))
        })?;
        gw_bundle::load_from(&ZipSource::from_bytes(zip))
            .map_err(|e| LoadError(format!("{name} revision {revision}: {e}")))
    }

    /// Load one revision's bundle from its zip, with its documents.
    pub async fn revision(
        &self,
        kind: BundleType,
        name: &str,
        revision: &str,
    ) -> Result<Bundle, LoadError> {
        let (_, mut record) = self.revision_record(kind, name, revision).await?;
        (record.name, record.revision) = (name.to_string(), revision.to_string());
        self.parse(&record).await
    }

    /// One revision's typed bundle. Parsed once per revision record; the
    /// zip is read again only when that record changes.
    pub async fn content(
        &self,
        kind: BundleType,
        name: &str,
        revision: &str,
    ) -> Result<BundleContent, LoadError> {
        let (stored, mut record) = self.revision_record(kind, name, revision).await?;
        let stamp = (stored.version, record.created_at.clone());
        if let Some(content) = self.cache.get(kind, name, revision, &stamp) {
            return Ok(content);
        }
        (record.name, record.revision) = (name.to_string(), revision.to_string());
        let content = self.parse(&record).await?.content;
        self.cache.put(kind, name, revision, stamp, &content);
        Ok(content)
    }
}
