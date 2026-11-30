//! LookupCache: reads a cached value into a flow variable.

use super::CacheTarget;
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::ElementReader;
use std::sync::Arc;

struct LookupCache {
    target: CacheTarget,
    assign_to: String,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    if reader
        .integer("CacheLookupTimeoutInSeconds")?
        .is_some_and(|t| t < 0)
    {
        let problem = "must not be negative (InvalidTimeout)";
        return Err(reader.error("CacheLookupTimeoutInSeconds", problem));
    }
    Ok(Arc::new(LookupCache {
        target: CacheTarget::read(def)?,
        assign_to: reader.required("AssignTo")?.to_string(),
    }))
}

#[async_trait]
impl Policy for LookupCache {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let key = self.target.key(ctx, &services);
        self.target.describe(ctx, "lookupcache", &key);
        // A store failure counts as a miss, as a lookup timeout does.
        let found = services.cache.get(&key).await.ok().flatten();
        let prefix = format!("lookupcache.{}", self.target.policy);
        ctx.set(&format!("{prefix}.assignto"), self.assign_to.as_str());
        ctx.set(&format!("{prefix}.cachehit"), found.is_some());
        if let Some(bytes) = found {
            ctx.set(
                &self.assign_to,
                String::from_utf8_lossy(&bytes).into_owned(),
            );
        }
        Ok(())
    }
}
