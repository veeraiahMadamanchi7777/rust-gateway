use super::{StoreResult, WindowAdd, WindowTotal};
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

    /// As [`increment`](Self::increment), but a counter that would pass
    /// `limit` is left as it is. Returns the total with `by` included
    /// either way, so a result above `limit` means nothing was added.
    /// Adapters make this atomic; this default is a read and a write.
    async fn increment_within(
        &self,
        key: &str,
        by: u64,
        window: Duration,
        limit: u64,
    ) -> StoreResult<u64> {
        let wanted = self.get(key).await?.saturating_add(by);
        if wanted > limit {
            return Ok(wanted);
        }
        self.increment(key, by, window).await
    }

    async fn reset(&self, key: &str) -> StoreResult<()>;

    /// Record a request in the exact sliding-window log of `key` and
    /// return the weight recorded in the last `add.length`. `None` means
    /// this store keeps no such log; callers then approximate the window
    /// with plain counters.
    async fn window_add(&self, _key: &str, _add: &WindowAdd) -> StoreResult<Option<WindowTotal>> {
        Ok(None)
    }

    /// Take `amount` back out of the sliding-window log of `key`, oldest
    /// first, or everything when `amount` is `None`.
    async fn window_take(&self, _key: &str, _amount: Option<u64>) -> StoreResult<()> {
        Ok(())
    }
}
