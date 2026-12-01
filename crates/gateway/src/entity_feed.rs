//! Keeps this instance's consumer record cache (`gw_domain::entity_cache`)
//! honest when keys, apps, developers or products are changed by another
//! instance: each such change on the feed drops the record, and a resync
//! empties the cache. Writes made through this instance already dropped
//! the record when they were made.

use gw_core::ports::{Change, ChangeStream};
use gw_domain::entity_cache::{is_cached, EntityCache};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::task::JoinHandle;

/// Follow `changes` until the feed closes, counting each change in
/// `applied` once it has been acted on.
pub fn follow(
    mut changes: Box<dyn ChangeStream>,
    cache: Arc<EntityCache>,
    applied: Arc<AtomicU64>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(change) = changes.next().await {
            match change {
                Change::Put { key, .. } | Change::Delete { key } if is_cached(key.kind) => {
                    cache.invalidate(&key)
                }
                Change::Resync => cache.clear(),
                _ => {}
            }
            applied.fetch_add(1, Ordering::SeqCst);
        }
    })
}
