//! Keeps this instance's key value map read cache honest when a map is
//! changed somewhere else (another instance's management API or policy):
//! every `KeyValueMap` change on the feed drops what was cached of that
//! map (`gw_domain::kvm_cache`).

use gw_core::ports::{CacheStore, Change, ChangeStream, EntityKind};
use std::sync::Arc;
use tokio::task::JoinHandle;

/// Follow `changes` until the feed closes.
pub fn follow(mut changes: Box<dyn ChangeStream>, cache: Arc<dyn CacheStore>) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(change) = changes.next().await {
            let (Change::Put { key, .. } | Change::Delete { key }) = change else {
                continue;
            };
            if key.kind == EntityKind::KeyValueMap {
                // A failed removal leaves the entry to expire by itself.
                let _ = gw_domain::kvm_cache::invalidate(cache.as_ref(), &key).await;
            }
        }
    })
}
