//! Redis adapters, for several gateway instances that must agree.
//! Redis must run with persistence on: it holds the API keys.
//!
//! Scripts touch keys they find in an index set, so these adapters work
//! with a single Redis (or a replicated one), not with Redis Cluster.
//!
//! Counter windows and cache lifetimes are measured with the `Clock`
//! port, like the memory adapters: the expiry time is stored with the
//! value and compared with the caller's clock. Redis's own key expiry is
//! set as well, only so that dead keys are eventually freed.

mod blob;
mod cache;
mod counter;
mod entity;
mod feed;
mod keys;
mod window_log;
mod wire;

pub use blob::RedisBlobStore;
pub use cache::RedisCacheStore;
pub use counter::RedisCounterStore;
pub use entity::RedisEntityStore;
pub use feed::RedisChangeFeed;

use gw_core::ports::{Clock, StoreError, StoreResult};
use keys::Keys;
use redis::aio::ConnectionManager;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// All five ports on one Redis.
pub struct RedisStores {
    pub entities: Arc<RedisEntityStore>,
    pub blobs: Arc<RedisBlobStore>,
    pub feed: Arc<RedisChangeFeed>,
    pub counters: Arc<RedisCounterStore>,
    pub cache: Arc<RedisCacheStore>,
}

/// Connects to `url` (`redis://host:port/db`). Every key and the change
/// channel start with `key_prefix`. The command connection reconnects by
/// itself; each feed subscriber has its own connection.
pub async fn connect(
    url: &str,
    key_prefix: &str,
    feed_capacity: usize,
    clock: Arc<dyn Clock>,
) -> StoreResult<RedisStores> {
    let client = redis::Client::open(url).map_err(unavailable)?;
    // A plain first connection fails at once when the server is not
    // there; the manager would retry for several seconds before saying so.
    let first = client.get_multiplexed_async_connection().await;
    drop(first.map_err(unavailable)?);
    let conn: ConnectionManager = client.get_connection_manager().await.map_err(unavailable)?;
    let keys = Keys::new(key_prefix);
    Ok(RedisStores {
        entities: Arc::new(RedisEntityStore::new(conn.clone(), keys.clone())),
        blobs: Arc::new(RedisBlobStore::new(conn.clone(), keys.clone())),
        feed: Arc::new(RedisChangeFeed::new(client, keys.channel(), feed_capacity)),
        counters: Arc::new(RedisCounterStore::new(
            conn.clone(),
            keys.clone(),
            clock.clone(),
        )),
        cache: Arc::new(RedisCacheStore::new(conn, keys, clock)),
    })
}

pub(crate) fn unavailable(error: redis::RedisError) -> StoreError {
    StoreError::Unavailable(format!("redis: {error}"))
}

/// Milliseconds since the Unix epoch, the form expiry times are stored in.
pub(crate) fn unix_millis(time: SystemTime) -> u64 {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    since.as_millis().min(u64::MAX as u128) as u64
}

/// A lifetime for Redis's own expiry, which rejects zero.
pub(crate) fn expiry_millis(lifetime: Duration) -> u64 {
    lifetime.as_millis().clamp(1, i64::MAX as u128) as u64
}
