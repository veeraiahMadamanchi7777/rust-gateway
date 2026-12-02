//! Building the adapters a [`StoreConfig`] names.

use crate::config::{HotBackend, RecordsBackend, StoreConfig};
use crate::file::{FileBlobStore, FileEntityStore, FileTokenStore};
use crate::memory::{
    LocalFeed, MemoryBlobStore, MemoryCacheStore, MemoryCounterStore, MemoryEntityStore,
    MemoryTokenStore,
};
use crate::Stores;
use gw_core::ports::{BlobStore, Clock, EntityStore, StoreError, StoreResult, TokenStore};
use std::sync::Arc;

impl StoreConfig {
    pub(crate) fn token_purge(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.token_purge_seconds)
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

    /// The adapters that need no network: memory or file records (and
    /// tokens), memory counters and cache.
    fn local_stores(&self, clock: Arc<dyn Clock>) -> Stores {
        let feed = LocalFeed::new(self.feed_capacity);
        let purge = self.token_purge();
        let (entities, blobs, tokens): (
            Arc<dyn EntityStore>,
            Arc<dyn BlobStore>,
            Arc<dyn TokenStore>,
        ) = if self.records == RecordsBackend::File {
            let entities = Arc::new(FileEntityStore::new(&self.data_dir, feed.clone()));
            if self.file_poll_ms > 0 {
                entities.watch(std::time::Duration::from_millis(self.file_poll_ms));
            }
            let tokens = FileTokenStore::new(&self.data_dir, clock.clone(), purge);
            (
                entities,
                Arc::new(FileBlobStore::new(&self.data_dir)),
                Arc::new(tokens),
            )
        } else {
            (
                Arc::new(MemoryEntityStore::new(feed.clone())),
                Arc::new(MemoryBlobStore::default()),
                Arc::new(MemoryTokenStore::new(clock.clone(), purge)),
            )
        };
        Stores {
            entities,
            blobs,
            feed: Arc::new(feed),
            counters: Arc::new(MemoryCounterStore::new(clock.clone())),
            cache: Arc::new(MemoryCacheStore::new(clock)),
            tokens,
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
            self.token_purge(),
        )
        .await?;
        let mut stores = self.local_stores(clock);
        if self.records == RecordsBackend::Redis {
            stores.entities = redis.entities;
            stores.blobs = redis.blobs;
            stores.feed = redis.feed;
            stores.tokens = redis.tokens;
        }
        if self.hot == HotBackend::Redis {
            stores.counters = redis.counters;
            stores.cache = redis.cache;
        }
        Ok(stores)
    }
}
