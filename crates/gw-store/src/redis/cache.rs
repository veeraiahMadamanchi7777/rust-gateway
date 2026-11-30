use super::{expiry_millis, keys::Keys, unavailable, unix_millis};
use async_trait::async_trait;
use gw_core::ports::{CacheStore, Clock, StoreResult};
use redis::aio::ConnectionManager;
use std::sync::Arc;
use std::time::Duration;

/// A cache shared by every instance. Each value is stored behind eight
/// bytes giving the time it expires (ms, big-endian, by the `Clock` port).
pub struct RedisCacheStore {
    conn: ConnectionManager,
    keys: Keys,
    clock: Arc<dyn Clock>,
}

impl RedisCacheStore {
    pub(crate) fn new(conn: ConnectionManager, keys: Keys, clock: Arc<dyn Clock>) -> Self {
        RedisCacheStore { conn, keys, clock }
    }

    /// One SCAN step: the next cursor and the keys found.
    async fn scan(&self, cursor: u64, pattern: &str) -> StoreResult<(u64, Vec<Vec<u8>>)> {
        redis::cmd("SCAN")
            .arg(cursor)
            .arg("MATCH")
            .arg(pattern)
            .arg("COUNT")
            .arg(500)
            .query_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)
    }
}

/// Makes `text` match only itself in a Redis glob pattern.
fn glob_literal(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '*' | '?' | '[' | ']' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[async_trait]
impl CacheStore for RedisCacheStore {
    async fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>> {
        let stored: Option<Vec<u8>> = redis::cmd("GET")
            .arg(self.keys.cache(key))
            .query_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)?;
        let Some((expires, value)) = stored.as_deref().and_then(|s| s.split_first_chunk::<8>())
        else {
            return Ok(None);
        };
        let live = u64::from_be_bytes(*expires) > unix_millis(self.clock.now());
        Ok(live.then(|| value.to_vec()))
    }

    async fn put(&self, key: &str, value: Vec<u8>, ttl: Duration) -> StoreResult<()> {
        let expires = unix_millis(self.clock.now() + ttl);
        let mut stored = expires.to_be_bytes().to_vec();
        stored.extend(value);
        redis::cmd("SET")
            .arg(self.keys.cache(key))
            .arg(stored)
            .arg("PX")
            .arg(expiry_millis(ttl))
            .query_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)
    }

    async fn remove(&self, key: &str) -> StoreResult<()> {
        redis::cmd("DEL")
            .arg(self.keys.cache(key))
            .query_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)
    }

    async fn remove_prefix(&self, prefix: &str) -> StoreResult<()> {
        let pattern = format!("{}*", glob_literal(&self.keys.cache(prefix)));
        let mut cursor = 0;
        loop {
            let (next, found) = self.scan(cursor, &pattern).await?;
            if !found.is_empty() {
                redis::cmd("UNLINK")
                    .arg(found)
                    .query_async::<()>(&mut self.conn.clone())
                    .await
                    .map_err(unavailable)?;
            }
            if next == 0 {
                return Ok(());
            }
            cursor = next;
        }
    }
}
