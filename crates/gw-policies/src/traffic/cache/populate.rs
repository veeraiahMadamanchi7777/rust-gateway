//! PopulateCache: writes the value of a flow variable to the cache.

use super::expiry::ExpirySettings;
use super::{CacheTarget, ENTRY_CANNOT_BE_CACHED};
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Variables};
use gw_kit::{store_fault, ElementReader};
use std::sync::Arc;

struct PopulateCache {
    target: CacheTarget,
    expiry: ExpirySettings,
    source: String,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    Ok(Arc::new(PopulateCache {
        target: CacheTarget::read(def)?,
        expiry: ExpirySettings::read(&reader)?,
        source: reader.required("Source")?.to_string(),
    }))
}

#[async_trait]
impl Policy for PopulateCache {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let policy = &self.target.policy;
        let Some(value) = ctx.get(&self.source) else {
            return Err(ENTRY_CANNOT_BE_CACHED.fail(ctx, "populatecache", policy, &[&self.source]));
        };
        let key = self.target.key(ctx, &services);
        let ttl = self.expiry.ttl(ctx, services.clock.now());
        self.target.describe(ctx, "populatecache", &key);
        let stored = services
            .cache
            .put(&key, value.to_string().into_bytes(), ttl)
            .await;
        stored.map_err(|e| store_fault(policy, e))
    }
}
