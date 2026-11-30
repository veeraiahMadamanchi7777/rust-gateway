use super::StoreResult;
use async_trait::async_trait;

/// Storage for uploaded bundle archives, which are too large to keep in
/// entity records. A proxy revision record points at its blob by key.
#[async_trait]
pub trait BlobStore: Send + Sync {
    async fn put(&self, key: &str, bytes: Vec<u8>) -> StoreResult<()>;

    async fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>>;

    async fn delete(&self, key: &str) -> StoreResult<bool>;
}
