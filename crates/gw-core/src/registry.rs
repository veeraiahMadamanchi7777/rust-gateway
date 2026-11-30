use crate::policy::{ConfigError, Policy, PolicyDef, PolicyFactory};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Maps a policy kind to the factory that builds it. Adding a policy to
/// the gateway is one `register` call.
#[derive(Default)]
pub struct PolicyRegistry {
    factories: BTreeMap<String, PolicyFactory>,
}

impl PolicyRegistry {
    pub fn register(&mut self, kind: &str, factory: PolicyFactory) {
        self.factories.insert(kind.to_string(), factory);
    }

    pub fn supports(&self, kind: &str) -> bool {
        self.factories.contains_key(kind)
    }

    pub fn kinds(&self) -> impl Iterator<Item = &str> {
        self.factories.keys().map(String::as_str)
    }

    pub fn build(&self, def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
        match self.factories.get(&def.kind) {
            Some(factory) => factory(def),
            None => Err(ConfigError::new(
                &def.name,
                format!("policy type `{}` is not supported", def.kind),
            )),
        }
    }
}
