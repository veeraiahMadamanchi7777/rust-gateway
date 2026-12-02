use gw_core::ports::{BlobStore, CacheStore, ChangeFeed, CounterStore, EntityStore, TokenStore};
use std::sync::Arc;

/// The storage ports, each backed by the adapter the configuration chose.
#[derive(Clone)]
pub struct Stores {
    pub entities: Arc<dyn EntityStore>,
    pub blobs: Arc<dyn BlobStore>,
    /// Announces every put and delete made through `entities`.
    pub feed: Arc<dyn ChangeFeed>,
    pub counters: Arc<dyn CounterStore>,
    pub cache: Arc<dyn CacheStore>,
    /// OAuth tokens; they follow the records backend, not on the feed.
    pub tokens: Arc<dyn TokenStore>,
}

/// A gateway instance's own state, with its local counters in memory.
pub fn local_state(clock: Arc<dyn gw_core::ports::Clock>) -> Arc<gw_core::LocalState> {
    let counters = crate::memory::MemoryCounterStore::new(clock);
    Arc::new(gw_core::LocalState::new(Arc::new(counters)))
}
