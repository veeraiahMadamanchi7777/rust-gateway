use super::{keys::Keys, unavailable};
use async_trait::async_trait;
use gw_core::ports::{BlobStore, StoreResult};
use redis::aio::ConnectionManager;

/// Blobs as plain Redis strings.
pub struct RedisBlobStore {
    conn: ConnectionManager,
    keys: Keys,
}

impl RedisBlobStore {
    pub(crate) fn new(conn: ConnectionManager, keys: Keys) -> Self {
        RedisBlobStore { conn, keys }
    }
}

#[async_trait]
impl BlobStore for RedisBlobStore {
    async fn put(&self, key: &str, bytes: Vec<u8>) -> StoreResult<()> {
        redis::cmd("SET")
            .arg(self.keys.blob(key))
            .arg(bytes)
            .query_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)
    }

    async fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>> {
        redis::cmd("GET")
            .arg(self.keys.blob(key))
            .query_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)
    }

    async fn delete(&self, key: &str) -> StoreResult<bool> {
        let removed: u8 = redis::cmd("DEL")
            .arg(self.keys.blob(key))
            .query_async(&mut self.conn.clone())
            .await
            .map_err(unavailable)?;
        Ok(removed == 1)
    }
}
