//! The cache policies: PopulateCache, LookupCache, InvalidateCache and
//! ResponseCache. They share key building and expiry settings.

mod entry;
mod expiry;
pub mod invalidate;
pub mod lookup;
pub mod populate;
pub mod response;

use gw_core::{ConfigError, Fault, MessageContext, PolicyDef, Services};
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

    /// Set `<family>.<policy>.cachename` and `.cachekey`.
    pub fn describe(&self, ctx: &mut MessageContext, family: &str, key: &str) {
        let prefix = format!("{family}.{}", self.policy);
        ctx.set(
            &format!("{prefix}.cachename"),
            self.keys.resource().unwrap_or_default(),
        );
        ctx.set(&format!("{prefix}.cachekey"), key);
    }
}

/// A cache store failure as a fault of the policy that hit it.
pub fn store_fault(policy: &str, error: impl ToString) -> Fault {
    let message = error.to_string();
    Fault::new(
        "CacheUnavailable",
        "policies.cache.CacheUnavailable",
        500,
        &message,
    )
    .from_policy(policy)
}
