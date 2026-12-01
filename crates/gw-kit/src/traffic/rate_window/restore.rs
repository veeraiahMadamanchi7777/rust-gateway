use super::{approximate as rolling, end_key, millis, set};
use gw_core::ports::{CounterStore, StoreResult};
use std::time::{Duration, SystemTime};

pub(super) async fn restore(
    counters: &dyn CounterStore,
    key: &str,
    now: SystemTime,
    amount: Option<u64>,
) -> StoreResult<()> {
    let used = counters.get(key).await?;
    counters.window_take(key, amount).await?;
    if used == 0 {
        return rolling::restore(counters, key, now, amount).await;
    }
    let end = counters.get(&end_key(key)).await?;
    let ttl = Duration::from_millis(end.saturating_sub(millis(now)));
    let left = used - amount.map_or(used, |a| a.min(used));
    set(counters, key, left, ttl).await
}
