use super::StoreResult;
use async_trait::async_trait;
use std::time::Duration;

/// Counters for quota and rate limits. With a shared adapter the count is
/// global across gateway instances; with the memory adapter it is local.
#[async_trait]
pub trait CounterStore: Send + Sync {
    /// Add `by` to the counter and return the new total. A counter that
    /// does not exist starts at zero and expires `window` after creation.
    async fn increment(&self, key: &str, by: u64, window: Duration) -> StoreResult<u64>;

    async fn get(&self, key: &str) -> StoreResult<u64>;

    async fn reset(&self, key: &str) -> StoreResult<()>;
}
