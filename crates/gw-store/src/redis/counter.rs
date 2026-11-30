use super::{expiry_millis, keys::Keys, unavailable, unix_millis, window_log};
use async_trait::async_trait;
use gw_core::ports::{Clock, CounterStore, StoreResult, WindowAdd, WindowTotal};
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

/// As `INCREMENT`, but adds nothing when the count would pass ARGV[5].
/// Returns the count with ARGV[1] included either way.
const INCREMENT_WITHIN: &str = r"
local ends = tonumber(redis.call('HGET', KEYS[1], 'ends'))
local live = ends and ends > tonumber(ARGV[2])
local count = live and tonumber(redis.call('HGET', KEYS[1], 'n') or '0') or 0
if count + tonumber(ARGV[1]) > tonumber(ARGV[5]) then
  return count + tonumber(ARGV[1])
end
if not live then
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

    async fn increment_within(
        &self,
        key: &str,
        by: u64,
        window: Duration,
        limit: u64,
    ) -> StoreResult<u64> {
        let now = self.clock.now();
        Script::new(INCREMENT_WITHIN)
            .key(self.keys.counter(key))
            .arg(by.min(i64::MAX as u64))
            .arg(unix_millis(now))
            .arg(unix_millis(now + window))
            .arg(expiry_millis(window))
            .arg(limit.min(i64::MAX as u64))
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

    async fn window_add(&self, key: &str, add: &WindowAdd) -> StoreResult<Option<WindowTotal>> {
        let keys = self.keys.window(key);
        window_log::add(&self.conn, keys, add).await.map(Some)
    }

    async fn window_take(&self, key: &str, amount: Option<u64>) -> StoreResult<()> {
        window_log::take(&self.conn, self.keys.window(key), amount).await
    }
}
