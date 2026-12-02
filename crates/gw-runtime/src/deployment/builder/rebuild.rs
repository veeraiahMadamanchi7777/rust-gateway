//! Rebuilding after one change: what the change did not touch keeps its
//! compiled form (and so its policies' state and its health monitors).

use super::super::compiled::CompiledProxy;
use super::super::{Deployment, Environment};
use super::DeploymentBuilder;
use crate::error::DeployError;
use crate::router::Router;
use crate::spec::{DeploymentSpec, EnvironmentSpec};
use std::collections::BTreeMap;
use std::sync::Arc;

/// How much of the deployment a change touched, as the loader reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rebuild {
    Everything,
    /// Every proxy and shared flow of one environment (for example, one
    /// of its target servers changed).
    Environment(String),
    /// One proxy of one environment.
    Bundle {
        environment: String,
        name: String,
    },
    /// The shared flows of one environment; its proxies are kept (they
    /// are compiled without their shared flows).
    SharedFlows(String),
    /// Nothing that is compiled: flow hooks, environment groups, an
    /// environment added or removed.
    Wiring,
}

impl Rebuild {
    /// Whether everything in `env` must be compiled again.
    fn whole(&self, env: &str) -> bool {
        match self {
            Rebuild::Everything => true,
            Rebuild::Environment(changed) => changed == env,
            Rebuild::Bundle { .. } | Rebuild::SharedFlows(_) | Rebuild::Wiring => false,
        }
    }

    /// Whether the proxy `name` of `env` must be compiled again.
    fn proxy(&self, env: &str, name: &str) -> bool {
        match self {
            Rebuild::Bundle {
                environment,
                name: changed,
            } => environment == env && changed == name,
            other => other.whole(env),
        }
    }

    /// Whether `env` is as it was, given its previous build.
    fn untouched(&self, spec: &EnvironmentSpec, previous: &Environment) -> bool {
        let touched = match self {
            Rebuild::Bundle { environment, .. } | Rebuild::SharedFlows(environment) => {
                environment == &spec.name
            }
            _ => false,
        };
        !touched && !self.whole(&spec.name) && previous.hooks == spec.flow_hooks
    }
}

/// The compiled form of `proxy` in `previous`, when `scope` leaves it.
pub(super) fn kept(
    previous: &Environment,
    scope: &Rebuild,
    env: &str,
    proxy: &gw_bundle::ApiProxy,
) -> Option<Arc<CompiledProxy>> {
    if scope.proxy(env, &proxy.name) {
        return None;
    }
    let found = previous.proxies.iter();
    let mut found = found.filter(|p| p.name == proxy.name && p.revision == proxy.revision);
    found.next().cloned()
}

impl DeploymentBuilder {
    /// As [`build`](Self::build), keeping from `previous` whatever
    /// `scope` says the change did not touch.
    pub async fn rebuild(
        &self,
        spec: &DeploymentSpec,
        previous: &Deployment,
        scope: &Rebuild,
    ) -> Result<Deployment, DeployError> {
        let mut environments = BTreeMap::new();
        for env in &spec.environments {
            let before = previous.environments.get(&env.name);
            let built = match before {
                Some(before) if scope.untouched(env, before) => before.clone(),
                Some(before) if !scope.whole(&env.name) => {
                    self.partly(&spec.organization, env, before, scope).await?
                }
                _ => self.environment(&spec.organization, env).await?,
            };
            environments.insert(env.name.clone(), built);
        }
        Ok(Deployment {
            organization: spec.organization.clone(),
            router: Router::build(&spec.env_groups, &environments)?,
            environments,
        })
    }

    /// One environment again, compiling only the proxies `scope` names
    /// and those `before` does not have.
    async fn partly(
        &self,
        org: &str,
        spec: &EnvironmentSpec,
        before: &Environment,
        scope: &Rebuild,
    ) -> Result<Arc<Environment>, DeployError> {
        self.assemble(org, spec, Some((before, scope))).await
    }
}
