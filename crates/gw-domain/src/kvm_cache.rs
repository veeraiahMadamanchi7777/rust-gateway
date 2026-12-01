//! The read cache of key value maps, defined once so the
//! KeyValueMapOperations policy (which fills it) and whoever changes a
//! map behind the policy's back (the management API, another instance)
//! agree on the keys.
//!
//! A cached entry lives under [`entry_key`] for the policy's
//! `ExpiryTimeInSecs`. A writer that does not go through the policy
//! calls [`invalidate`] after its write: every cached entry of that map
//! is dropped and the next read comes from the entity store. An instance
//! whose cache is its own (not shared through Redis) calls it too when
//! the change feed reports a `KeyValueMap` record changed.

use gw_core::ports::{CacheStore, EntityKey, StoreResult};

fn prefix(map: &EntityKey) -> String {
    format!("kvm:{}:", map.path())
}

/// The cache key of one entry of the map stored at `map`.
pub fn entry_key(map: &EntityKey, entry: &str) -> String {
    format!("{}{entry}", prefix(map))
}

/// Drop every cached entry of the map stored at `map`.
pub async fn invalidate(cache: &dyn CacheStore, map: &EntityKey) -> StoreResult<()> {
    cache.remove_prefix(&prefix(map)).await
}
