//! The proxies and shared flows deployed to an environment, loaded from
//! the zips of their deployed revisions.

use super::{store_error, StoreLoader};
use crate::records::{BundleType, Deployment, Revision};
use gw_bundle::{ApiProxy, Bundle, BundleContent, SharedFlowBundle, ZipSource};
use gw_core::ports::{EntityKey, EntityKind, Scope};
use gw_runtime::LoadError;

type Deployed = (Vec<ApiProxy>, Vec<SharedFlowBundle>);

impl StoreLoader {
    pub(crate) async fn deployed(&self, env: &str) -> Result<Deployed, LoadError> {
        let scope = Scope::Environment(env.to_string());
        let deployments = self
            .list::<Deployment>(&scope, EntityKind::Deployment)
            .await?;
        let (mut proxies, mut shared_flows) = (Vec::new(), Vec::new());
        for (record_name, deployment) in deployments {
            let Some((kind, name)) = Deployment::parse_name(&record_name) else {
                continue;
            };
            let bundle = self.revision(kind, name, &deployment.revision).await?;
            match bundle.content {
                BundleContent::Proxy(mut proxy) => {
                    proxy.name = name.to_string();
                    proxy.revision = deployment.revision.clone();
                    proxies.push(proxy);
                }
                BundleContent::SharedFlow(mut flow) => {
                    flow.name = name.to_string();
                    flow.revision = deployment.revision.clone();
                    shared_flows.push(flow);
                }
            }
        }
        Ok((proxies, shared_flows))
    }

    /// Load one revision's bundle from its zip.
    pub async fn revision(
        &self,
        kind: BundleType,
        name: &str,
        revision: &str,
    ) -> Result<Bundle, LoadError> {
        let missing = || {
            LoadError(format!(
                "{} {name} revision {revision} is missing",
                kind.collection()
            ))
        };
        let scope = Scope::Proxy(name.to_string());
        let key = EntityKey::new(&self.org, scope, kind.revision_kind(), revision);
        let record = self.entities.get(&key).await.map_err(store_error)?;
        let record = record.ok_or_else(missing)?;
        let revision_record: Revision = serde_json::from_value(record.body)
            .map_err(|e| LoadError(format!("{name} revision {revision}: {e}")))?;
        let zip = self.blobs.get(&revision_record.bundle).await;
        let zip = zip.map_err(store_error)?.ok_or_else(missing)?;
        gw_bundle::load_from(&ZipSource::from_bytes(zip))
            .map_err(|e| LoadError(format!("{name} revision {revision}: {e}")))
    }
}
