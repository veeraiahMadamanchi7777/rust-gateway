//! LookupCache: reads a cached value into a flow variable.

use super::lookup_timeout::LookupTimeout;
use super::CacheTarget;
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::ElementReader;
use std::sync::Arc;

/// The documented default of `<CacheLookupTimeoutInSeconds>` here.
const DEFAULT_TIMEOUT_SECONDS: u64 = 12;

struct LookupCache {
    target: CacheTarget,
    assign_to: String,
    timeout: LookupTimeout,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    Ok(Arc::new(LookupCache {
        target: CacheTarget::read(def)?,
        assign_to: reader.required("AssignTo")?.to_string(),
        timeout: LookupTimeout::read(&reader, DEFAULT_TIMEOUT_SECONDS)?,
    }))
}

#[async_trait]
impl Policy for LookupCache {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let key = self.target.key(ctx, &services);
        self.target.describe(ctx, "lookupcache", "");
        let found = self.timeout.get(&*services.cache, &key).await;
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
