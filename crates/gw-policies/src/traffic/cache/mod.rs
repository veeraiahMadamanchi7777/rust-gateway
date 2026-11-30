//! The cache policies: PopulateCache, LookupCache, InvalidateCache and
//! ResponseCache. They share key building and expiry settings.

mod entry;
mod expiry;
mod header_ttl;
pub mod invalidate;
pub mod lookup;
mod lookup_timeout;
pub mod populate;
pub mod response;

use gw_core::{ConfigError, MessageContext, PolicyDef, Services};
use gw_kit::{CacheKeyBuilder, ElementReader};

gw_kit::fault_catalog! { "policies.populatecache" =>
    ENTRY_CANNOT_BE_CACHED: EntryCannotBeCached, 500, "[{0}] can not be cached. Only serializable entries are cached.";
}

/// What every cache policy has: its name and how it builds keys.
pub struct CacheTarget {
    pub policy: String,
    pub keys: CacheKeyBuilder,
}

impl CacheTarget {
    pub fn read(def: &PolicyDef) -> Result<CacheTarget, ConfigError> {
        let reader = ElementReader::new(&def.name, &def.config);
        Ok(CacheTarget {
            policy: def.name.clone(),
            keys: CacheKeyBuilder::read(&reader)?,
        })
    }

    pub fn key(&self, ctx: &MessageContext, services: &Services) -> String {
        self.keys
            .build(&services.organization, &services.environment, ctx)
    }

    /// Set `<family>.<policy>.cachename` and `.cachekey` (the key in the
    /// form the Apigee documentation shows it, plus `suffix`).
    pub fn describe(&self, ctx: &mut MessageContext, family: &str, suffix: &str) {
        let services = ctx.services().ok();
        let (org, env) = match &services {
            Some(services) => (
                services.organization.as_str(),
                services.environment.as_str(),
            ),
            None => ("", ""),
        };
        let key = format!("{}{suffix}", self.keys.shown(org, env, ctx));
        let prefix = format!("{family}.{}", self.policy);
        ctx.set(
            &format!("{prefix}.cachename"),
            self.keys.resource().unwrap_or_default(),
        );
        ctx.set(&format!("{prefix}.cachekey"), key);
    }
}
