use gw_core::ports::{BlobStore, CacheStore, ChangeFeed, CounterStore, EntityStore};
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
}
