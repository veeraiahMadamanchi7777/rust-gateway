//! Builds a `Deployment` from a spec, the policy registry and the ports.

mod rebuild;
use super::announce::{Fresh, FreshPolicy};
use super::compile;
use super::compiled::{CompiledProxy, CompiledStep};
use super::policies::PolicySet;
use super::{Deployment, Environment, ResponseHooks};
use crate::engine::invoker::EnvInvoker;
use crate::error::DeployError;
use crate::observe::NoObserver;
use crate::router::Router;
use crate::spec::{DeploymentSpec, EnvironmentSpec};
use crate::target::{load_servers, TargetContext};
use gw_bundle::SharedFlowBundle;
use gw_core::ports::{CacheStore, Clock, CounterStore, EntityStore, HttpClient, TokenStore};
use gw_core::{DeployContext, FlowObserver, LocalState, PolicyRegistry, Services};
use rebuild::kept;
pub use rebuild::Rebuild;
use std::collections::BTreeMap;
use std::sync::{Arc, Weak};

/// The adapters chosen at start-up.
#[derive(Clone)]
pub struct Ports {
    pub entities: Arc<dyn EntityStore>,
    pub counters: Arc<dyn CounterStore>,
    /// Made once per instance; every snapshot's `Services` share it.
    pub local: Arc<LocalState>,
    pub cache: Arc<dyn CacheStore>,
    pub tokens: Arc<dyn TokenStore>,
    pub clock: Arc<dyn Clock>,
    pub http: Arc<dyn HttpClient>,
}

pub struct DeploymentBuilder {
    registry: PolicyRegistry,
    pub(super) ports: Ports,
    pub(super) observer: Arc<dyn FlowObserver>,
    pub(super) response_hooks: ResponseHooks,
}

impl DeploymentBuilder {
    pub fn new(registry: PolicyRegistry, ports: Ports) -> Self {
        let response_hooks = registry.response_finalizers().into();
        DeploymentBuilder {
            registry,
            ports,
            observer: Arc::new(NoObserver),
            response_hooks,
        }
    }

    /// The observer every deployment built from now on reports to.
    pub fn with_observer(mut self, observer: Arc<dyn FlowObserver>) -> Self {
        self.observer = observer;
        self
    }

    /// Builds every policy once. Any error fails the whole deployment.
    /// Must run inside a tokio runtime: health monitors start here.
    pub async fn build(&self, spec: &DeploymentSpec) -> Result<Deployment, DeployError> {
        let mut environments = BTreeMap::new();
        for env in &spec.environments {
            let built = self.environment(&spec.organization, env).await?;
            environments.insert(env.name.clone(), built);
        }
        Ok(Deployment {
            organization: spec.organization.clone(),
            router: Router::build(&spec.env_groups, &environments)?,
            environments,
        })
    }

    pub(super) async fn environment(
        &self,
        org: &str,
        spec: &EnvironmentSpec,
    ) -> Result<Arc<Environment>, DeployError> {
        self.assemble(org, spec, None).await
    }

    /// The one place an `Environment` is put together. With `reuse`, a
    /// proxy that the change did not touch keeps its compiled form.
    pub(super) async fn assemble(
        &self,
        org: &str,
        spec: &EnvironmentSpec,
        reuse: Option<(&Environment, &Rebuild)>,
    ) -> Result<Arc<Environment>, DeployError> {
        let entities = self.ports.entities.as_ref();
        let servers = load_servers(entities, org, &spec.name).await?;
        let tls = gw_domain::entities::TlsStores::load(entities, org, &spec.name).await;
        let tls = Arc::new(tls.map_err(|e| DeployError::Store(e.to_string()))?);
        let ssl_enforce = super::env_settings::ssl_enforce(entities, org, &spec.name).await?;
        let targets = TargetContext {
            servers: &servers,
            http: self.ports.http.clone(),
            tls: tls.clone(),
        };
        let (mut proxies, mut fresh) = (Vec::new(), Vec::new());
        for proxy in &spec.proxies {
            let old = reuse.and_then(|(before, scope)| kept(before, scope, &spec.name, proxy));
            proxies.push(match old {
                Some(old) => old,
                None => Arc::new(self.proxy(org, &spec.name, proxy, &targets, &mut fresh)?),
            });
        }
        let mut shared_flows = BTreeMap::new();
        for bundle in &spec.shared_flows {
            let flow = self.shared_flow(org, &spec.name, bundle, &mut fresh)?;
            shared_flows.insert(bundle.name.clone(), flow);
        }
        Ok(Arc::new_cyclic(|env| Environment {
            organization: org.to_string(),
            name: spec.name.clone(),
            services: Arc::new(self.services(org, &spec.name, env.clone())),
            proxies,
            shared_flows,
            hooks: spec.flow_hooks.clone(),
            observer: self.observer.clone(),
            response_hooks: self.response_hooks.clone(),
            tls,
            ssl_enforce,
            fresh: Fresh::new(fresh),
        }))
    }

    pub(super) fn proxy(
        &self,
        org: &str,
        env: &str,
        proxy: &gw_bundle::ApiProxy,
        targets: &TargetContext,
        fresh: &mut Vec<FreshPolicy>,
    ) -> Result<CompiledProxy, DeployError> {
        let bundle = format!("proxy {}", proxy.name);
        let policies = Arc::new(proxy.policies.clone());
        let context = DeployContext::proxy(org, env, &proxy.name, policies);
        let set = PolicySet::build(&bundle, &context, &self.registry)?;
        let at = (proxy.name.clone(), proxy.revision.clone());
        fresh.extend(set.policies().map(|policy| FreshPolicy {
            proxy: Some(at.clone()),
            policy,
        }));
        compile::proxy(proxy, &set, targets)
    }

    pub(super) fn shared_flow(
        &self,
        org: &str,
        env: &str,
        bundle: &SharedFlowBundle,
        fresh: &mut Vec<FreshPolicy>,
    ) -> Result<Vec<CompiledStep>, DeployError> {
        let label = format!("shared flow {}", bundle.name);
        let policies = Arc::new(bundle.policies.clone());
        let context = DeployContext::shared_flow(org, env, policies);
        let set = PolicySet::build(&label, &context, &self.registry)?;
        let made = set.policies().map(|policy| FreshPolicy {
            proxy: None,
            policy,
        });
        fresh.extend(made);
        let mut steps = Vec::new();
        for flow in &bundle.flows {
            steps.extend(set.steps(&flow.steps)?);
        }
        Ok(steps)
    }

    pub(super) fn services(
        &self,
        org: &str,
        env: &str,
        environment: Weak<Environment>,
    ) -> Services {
        Services {
            organization: org.to_string(),
            environment: env.to_string(),
            entities: self.ports.entities.clone(),
            counters: self.ports.counters.clone(),
            local: self.ports.local.clone(),
            cache: self.ports.cache.clone(),
            tokens: self.ports.tokens.clone(),
            clock: self.ports.clock.clone(),
            http: self.ports.http.clone(),
            flows: Arc::new(EnvInvoker(environment)),
        }
    }
}
