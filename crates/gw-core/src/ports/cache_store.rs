use super::StoreResult;
use async_trait::async_trait;
use std::time::Duration;

/// Cache for responses, lookups and key-value map reads.
#[async_trait]
pub trait CacheStore: Send + Sync {
    async fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>>;

    async fn put(&self, key: &str, value: Vec<u8>, ttl: Duration) -> StoreResult<()>;

    async fn remove(&self, key: &str) -> StoreResult<()>;

    /// Remove every entry whose key starts with `prefix`.
    async fn remove_prefix(&self, prefix: &str) -> StoreResult<()>;
}
