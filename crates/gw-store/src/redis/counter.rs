use super::{expiry_millis, keys::Keys, unavailable, unix_millis};
use async_trait::async_trait;
use gw_core::ports::{Clock, CounterStore, StoreResult};
use redis::aio::ConnectionManager;
use redis::Script;
use std::sync::Arc;
use std::time::Duration;

/// Starts a new window if there is none or it has ended, then adds.
/// Atomic, so instances incrementing at once never lose a count.
/// KEYS: counter. ARGV: by, now, window end, window length (all ms).
const INCREMENT: &str = r"
local ends = tonumber(redis.call('HGET', KEYS[1], 'ends'))
if not ends or ends <= tonumber(ARGV[2]) then
  redis.call('DEL', KEYS[1])
  redis.call('HSET', KEYS[1], 'ends', ARGV[3])
  redis.call('PEXPIRE', KEYS[1], ARGV[4])
end
return redis.call('HINCRBY', KEYS[1], 'n', ARGV[1])
";

/// Counters shared by every instance: a hash with the count (`n`) and
/// the time its window ends (`ends`, by the `Clock` port).
pub struct RedisCounterStore {
    conn: ConnectionManager,
    keys: Keys,
    clock: Arc<dyn Clock>,
}

impl RedisCounterStore {
    pub(crate) fn new(conn: ConnectionManager, keys: Keys, clock: Arc<dyn Clock>) -> Self {
        RedisCounterStore { conn, keys, clock }
    }
}

#[async_trait]
impl CounterStore for RedisCounterStore {
    async fn increment(&self, key: &str, by: u64, window: Duration) -> StoreResult<u64> {
        let now = self.clock.now();
        Script::new(INCREMENT)
            .key(self.keys.counter(key))
            .arg(by.min(i64::MAX as u64))
            .arg(unix_millis(now))
            .arg(unix_millis(now + window))
            .arg(expiry_millis(window))
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)
    }

    async fn get(&self, key: &str) -> StoreResult<u64> {
        let (count, ends): (Option<u64>, Option<u64>) = redis::cmd("HMGET")
            .arg(self.keys.counter(key))
            .arg(&["n", "ends"])
            .query_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)?;
        let live = ends.is_some_and(|ends| ends > unix_millis(self.clock.now()));
        Ok(count.filter(|_| live).unwrap_or(0))
    }

    async fn reset(&self, key: &str) -> StoreResult<()> {
        redis::cmd("DEL")
            .arg(self.keys.counter(key))
            .query_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)
    }
}
