//! Bringing a spec up to date after one change: only the record that
//! changed is read again, and the result says how much of the
//! deployment has to be rebuilt.

use super::bundles::{put_in, take_out};
use super::StoreLoader;
use crate::records::{env_key, BundleType, Deployment};
use gw_core::ports::{Change, EntityKey, EntityKind, Scope};
use gw_runtime::{DeploymentSpec, EnvironmentSpec, LoadError, Rebuild};

fn environment<'a>(spec: &'a mut DeploymentSpec, name: &str) -> Option<&'a mut EnvironmentSpec> {
    spec.environments.iter_mut().find(|e| e.name == name)
}

fn names(spec: &DeploymentSpec) -> Vec<String> {
    spec.environments.iter().map(|e| e.name.clone()).collect()
}

impl StoreLoader {
    pub(crate) async fn apply_change(
        &self,
        spec: &mut DeploymentSpec,
        change: &Change,
    ) -> Result<Rebuild, LoadError> {
        let key = match change {
            Change::Put { key, .. } | Change::Delete { key } => key,
            Change::Resync => return self.reload(spec).await,
        };
        match (&key.scope, key.kind) {
            (Scope::Environment(env), EntityKind::Deployment) => {
                self.deployment(spec, env, &key.name).await
            }
            (Scope::Environment(env), EntityKind::FlowHook) => {
                if let Some(target) = environment(spec, env) {
                    target.flow_hooks = self.flow_hooks(env).await?;
                }
                Ok(Rebuild::Wiring)
            }
            (Scope::Environment(env), EntityKind::ResourceFile) => {
                self.resources_changed(spec, env).await
            }
            (Scope::Environment(env), _) => Ok(Rebuild::Environment(env.clone())),
            (_, EntityKind::EnvGroup | EntityKind::EnvGroupAttachment) => {
                spec.env_groups = self.env_groups(&names(spec)).await?;
                Ok(Rebuild::Wiring)
            }
            (_, EntityKind::Environment) => self.environment_changed(spec, &key.name).await,
            (Scope::Proxy(name), EntityKind::ProxyRevision | EntityKind::SharedFlowRevision) => {
                self.revision_changed(spec, key, name).await
            }
            _ => Ok(Rebuild::Wiring),
        }
    }

    /// A resource file of `env` changed: every policy of the environment
    /// may name it.
    async fn resources_changed(
        &self,
        spec: &mut DeploymentSpec,
        env: &str,
    ) -> Result<Rebuild, LoadError> {
        let files = self.env_resources(env).await?;
        if let Some(target) = environment(spec, env) {
            target.resources = files;
            super::resources::attach_all(target);
        }
        Ok(Rebuild::Environment(env.to_string()))
    }

    async fn reload(&self, spec: &mut DeploymentSpec) -> Result<Rebuild, LoadError> {
        *spec = gw_runtime::SnapshotLoader::load_all(self).await?;
        Ok(Rebuild::Everything)
    }

    /// The deployment record `record` of `env` was written or deleted.
    async fn deployment(
        &self,
        spec: &mut DeploymentSpec,
        env: &str,
        record: &str,
    ) -> Result<Rebuild, LoadError> {
        let Some((kind, name)) = Deployment::parse_name(record) else {
            return Ok(Rebuild::Wiring);
        };
        let key = env_key(&self.org, env, EntityKind::Deployment, record);
        let stored: Option<Deployment> = self.one(&key).await?;
        let revision = stored.as_ref().map(|d| d.revision.as_str());
        let Some(target) = environment(spec, env) else {
            return Ok(Rebuild::Wiring);
        };
        match revision {
            Some(rev) => put_in(target, self.content(kind, name, rev).await?, name, rev),
            None => take_out(target, kind, name),
        }
        self.cache.keep_only(kind, name, revision);
        Ok(match kind {
            BundleType::Proxy => Rebuild::Bundle {
                environment: env.to_string(),
                name: name.to_string(),
            },
            // Proxies are compiled without their shared flows; the
            // environment's flows are compiled on every rebuild.
            BundleType::SharedFlow => Rebuild::Bundle {
                environment: env.to_string(),
                name: String::new(),
            },
        })
    }

    async fn environment_changed(
        &self,
        spec: &mut DeploymentSpec,
        name: &str,
    ) -> Result<Rebuild, LoadError> {
        let exists = self.environment_names().await?.iter().any(|n| n == name);
        let loaded = spec.environments.iter().any(|e| e.name == name);
        match (exists, loaded) {
            (true, false) => {
                spec.environments.push(self.environment(name).await?);
                spec.environments.sort_by(|a, b| a.name.cmp(&b.name));
            }
            (false, true) => spec.environments.retain(|e| e.name != name),
            // Its properties (`features.SSLInfo.Enforce`) are compiled
            // into every target of the environment.
            (true, true) => return Ok(Rebuild::Environment(name.to_string())),
            (false, false) => return Ok(Rebuild::Wiring),
        }
        spec.env_groups = self.env_groups(&names(spec)).await?;
        Ok(Rebuild::Wiring)
    }

    /// A revision record changed: what is deployed from it is read again.
    async fn revision_changed(
        &self,
        spec: &mut DeploymentSpec,
        key: &EntityKey,
        name: &str,
    ) -> Result<Rebuild, LoadError> {
        let kind = match key.kind {
            EntityKind::SharedFlowRevision => BundleType::SharedFlow,
            _ => BundleType::Proxy,
        };
        let deployed = |env: &EnvironmentSpec| match kind {
            BundleType::Proxy => env
                .proxies
                .iter()
                .any(|p| p.name == name && p.revision == key.name),
            BundleType::SharedFlow => {
                let mut flows = env.shared_flows.iter();
                flows.any(|f| f.name == name && f.revision == key.name)
            }
        };
        if !spec.environments.iter().any(deployed) {
            return Ok(Rebuild::Wiring);
        }
        self.reload(spec).await
    }
}
