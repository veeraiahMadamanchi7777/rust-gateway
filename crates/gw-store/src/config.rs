use crate::file::{FileBlobStore, FileEntityStore};
use crate::memory::{
    LocalFeed, MemoryBlobStore, MemoryCacheStore, MemoryCounterStore, MemoryEntityStore,
};
use crate::Stores;
use gw_core::ports::{Clock, StoreError, StoreResult};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Where records, bundle archives and the change feed live.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordsBackend {
    /// Lost on exit; for tests and trials.
    #[default]
    Memory,
    /// JSON files under `data_dir`; for a single instance.
    File,
    /// Shared by several instances.
    Redis,
}

/// Where counters and cache entries live.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HotBackend {
    /// Per instance.
    #[default]
    Memory,
    /// Global across instances.
    Redis,
}

/// Which adapter backs each storage port. Read from the gateway's
/// configuration file, or built in code with the constructors below.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StoreConfig {
    pub records: RecordsBackend,
    pub hot: HotBackend,
    /// Used when `records` is `file`.
    pub data_dir: PathBuf,
    /// Required when either backend is `redis`.
    pub redis_url: Option<String>,
    /// Prepended to every Redis key and channel name.
    pub redis_key_prefix: String,
    /// Changes a feed subscriber may leave unread before it is sent
    /// `Change::Resync` instead of the changes it missed.
    pub feed_capacity: usize,
    /// With `records: file`: how often, in milliseconds, the data
    /// directory is checked for records another process wrote. 0 turns
    /// the check off (one process owns the directory).
    pub file_poll_ms: u64,
}

impl Default for StoreConfig {
    fn default() -> Self {
        StoreConfig {
            records: RecordsBackend::Memory,
            hot: HotBackend::Memory,
            data_dir: PathBuf::from("data"),
            redis_url: None,
            redis_key_prefix: "gw".to_string(),
            feed_capacity: LocalFeed::DEFAULT_CAPACITY,
            file_poll_ms: 1000,
        }
    }
}

impl StoreConfig {
    pub fn memory() -> Self {
        StoreConfig::default()
    }

    /// Records and blobs in files under `data_dir`; counters and cache in memory.
    pub fn file(data_dir: impl AsRef<Path>) -> Self {
        StoreConfig {
            records: RecordsBackend::File,
            data_dir: data_dir.as_ref().to_path_buf(),
            ..StoreConfig::default()
        }
    }

    /// Everything in Redis.
    pub fn redis(url: &str) -> Self {
        StoreConfig {
            records: RecordsBackend::Redis,
            hot: HotBackend::Redis,
            redis_url: Some(url.to_string()),
            ..StoreConfig::default()
        }
    }

    pub fn with_hot(mut self, hot: HotBackend) -> Self {
        self.hot = hot;
        self
    }

    pub fn with_redis_url(mut self, url: &str) -> Self {
        self.redis_url = Some(url.to_string());
        self
    }

    pub fn with_key_prefix(mut self, prefix: &str) -> Self {
        self.redis_key_prefix = prefix.to_string();
        self
    }

    pub fn with_feed_capacity(mut self, capacity: usize) -> Self {
        self.feed_capacity = capacity;
        self
    }

    fn uses_redis(&self) -> bool {
        self.records == RecordsBackend::Redis || self.hot == HotBackend::Redis
    }

    /// Builds the chosen adapters. Expiry of counters and cache entries
    /// is measured with `clock`.
    pub async fn build(&self, clock: Arc<dyn Clock>) -> StoreResult<Stores> {
        if self.feed_capacity == 0 {
            return Err(StoreError::Invalid(
                "feed_capacity must be at least 1".into(),
            ));
        }
        if self.uses_redis() {
            return self.build_with_redis(clock).await;
        }
        Ok(self.local_stores(clock))
    }

    /// The adapters that need no network: memory or file records, memory
    /// counters and cache.
    fn local_stores(&self, clock: Arc<dyn Clock>) -> Stores {
        let feed = LocalFeed::new(self.feed_capacity);
        let (entities, blobs): (
            Arc<dyn gw_core::ports::EntityStore>,
            Arc<dyn gw_core::ports::BlobStore>,
        ) = if self.records == RecordsBackend::File {
            let entities = Arc::new(FileEntityStore::new(&self.data_dir, feed.clone()));
            if self.file_poll_ms > 0 {
                entities.watch(std::time::Duration::from_millis(self.file_poll_ms));
            }
            (entities, Arc::new(FileBlobStore::new(&self.data_dir)))
        } else {
            (
                Arc::new(MemoryEntityStore::new(feed.clone())),
                Arc::new(MemoryBlobStore::default()),
            )
        };
        Stores {
            entities,
            blobs,
            feed: Arc::new(feed),
            counters: Arc::new(MemoryCounterStore::new(clock.clone())),
            cache: Arc::new(MemoryCacheStore::new(clock)),
        }
    }

    #[cfg(not(feature = "redis"))]
    async fn build_with_redis(&self, _clock: Arc<dyn Clock>) -> StoreResult<Stores> {
        Err(StoreError::Invalid(
            "a redis backend is configured, but gw-store was built without the `redis` feature"
                .into(),
        ))
    }

    #[cfg(feature = "redis")]
    async fn build_with_redis(&self, clock: Arc<dyn Clock>) -> StoreResult<Stores> {
        let url = self.redis_url.as_deref().ok_or_else(|| {
            StoreError::Invalid("a redis backend is configured, but redis_url is not set".into())
        })?;
        let redis = crate::redis::connect(
            url,
            &self.redis_key_prefix,
            self.feed_capacity,
            clock.clone(),
        )
        .await?;
        let mut stores = self.local_stores(clock);
        if self.records == RecordsBackend::Redis {
            stores.entities = redis.entities;
            stores.blobs = redis.blobs;
            stores.feed = redis.feed;
        }
        if self.hot == HotBackend::Redis {
            stores.counters = redis.counters;
            stores.cache = redis.cache;
        }
        Ok(stores)
    }
}
