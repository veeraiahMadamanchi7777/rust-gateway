use super::{EntityKey, EntityKind, Record, Scope, StoreResult};
use async_trait::async_trait;

/// What the writer believes is stored, checked atomically by `put`. This is
/// what keeps two management API instances from overwriting each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    /// Write regardless of what is there.
    Any,
    /// Create only; fail if the record exists.
    Absent,
    /// Update only if the stored version is this one.
    Version(u64),
}

/// The system of record for configuration and API consumers: proxies,
/// deployments, target servers, KVMs, products, developers, apps and keys.
#[async_trait]
pub trait EntityStore: Send + Sync {
    async fn get(&self, key: &EntityKey) -> StoreResult<Option<Record>>;

    /// As [`get`](Self::get), but a copy read no more than `max_age` ago
    /// may be returned instead, if the store keeps one. Stores without a
    /// read cache read the record.
    async fn get_within(
        &self,
        key: &EntityKey,
        max_age: std::time::Duration,
    ) -> StoreResult<Option<Record>> {
        let _ = max_age;
        self.get(key).await
    }

    async fn list(&self, org: &str, scope: &Scope, kind: EntityKind) -> StoreResult<Vec<Record>>;

    /// Write a record and return its new version.
    async fn put(
        &self,
        key: &EntityKey,
        body: serde_json::Value,
        expected: Expected,
    ) -> StoreResult<u64>;

    /// Returns false when there was nothing to delete.
    async fn delete(&self, key: &EntityKey) -> StoreResult<bool>;
}
