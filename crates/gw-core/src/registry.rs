use crate::deploy_context::DeployContext;
use crate::policy::{ConfigError, Policy, PolicyDef, PolicyFactory};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Builds a policy that also needs to know where it is deployed.
pub type DeployedPolicyFactory =
    fn(&PolicyDef, &DeployContext) -> Result<Arc<dyn Policy>, ConfigError>;

#[derive(Clone, Copy)]
enum Factory {
    Plain(PolicyFactory),
    Deployed(DeployedPolicyFactory),
}

/// Maps a policy kind to the factory that builds it. Adding a policy to
/// the gateway is one `register` call.
#[derive(Default)]
pub struct PolicyRegistry {
    factories: BTreeMap<String, Factory>,
}

impl PolicyRegistry {
    /// A policy whose configuration is all it needs.
    pub fn register(&mut self, kind: &str, factory: PolicyFactory) {
        self.factories
            .insert(kind.to_string(), Factory::Plain(factory));
    }

    /// A policy that also reads the deployment context.
    pub fn register_deployed(&mut self, kind: &str, factory: DeployedPolicyFactory) {
        self.factories
            .insert(kind.to_string(), Factory::Deployed(factory));
    }

    pub fn supports(&self, kind: &str) -> bool {
        self.factories.contains_key(kind)
    }

    pub fn kinds(&self) -> impl Iterator<Item = &str> {
        self.factories.keys().map(String::as_str)
    }

    /// Builds a policy on its own, outside any deployment.
    pub fn build(&self, def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
        self.build_in(def, &DeployContext::default())
    }

    /// Builds a policy of the deployment `context` describes.
    pub fn build_in(
        &self,
        def: &PolicyDef,
        context: &DeployContext,
    ) -> Result<Arc<dyn Policy>, ConfigError> {
        match self.factories.get(&def.kind) {
            Some(Factory::Plain(factory)) => factory(def),
            Some(Factory::Deployed(factory)) => factory(def, context),
            None => Err(ConfigError::new(
                &def.name,
                format!("policy type `{}` is not supported", def.kind),
            )),
        }
    }
}
