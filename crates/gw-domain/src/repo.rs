//! The one typed repository over the entity store: decode a record into
//! its shape, encode a shape into a record, and write it stating what the
//! writer expects to find. The management API, the control plane's
//! loader and the policies' record helpers ([`crate::entities`]) all go
//! through these functions and only add their own error mapping.

use gw_core::ports::{
    EntityKey, EntityKind, EntityStore, Expected, Scope, StoreError, StoreResult,
};
use serde::de::DeserializeOwned;
use serde::Serialize;

/// A record read for an update: its body and the version to expect.
pub struct Versioned<T> {
    pub body: T,
    pub version: u64,
}

/// `Kind name`, how errors name a record.
pub fn describe(key: &EntityKey) -> String {
    format!("{:?} {}", key.kind, key.name)
}

/// Decode a record body, naming the record in the error.
pub fn decode<T: DeserializeOwned>(body: serde_json::Value, what: &str) -> StoreResult<T> {
    serde_json::from_value(body).map_err(|e| StoreError::Invalid(format!("{what}: {e}")))
}

pub fn encode<T: Serialize>(body: &T) -> StoreResult<serde_json::Value> {
    serde_json::to_value(body).map_err(|e| StoreError::Invalid(e.to_string()))
}

/// One record with its version; `None` when it does not exist.
pub async fn find<T: DeserializeOwned>(
    store: &dyn EntityStore,
    key: &EntityKey,
) -> StoreResult<Option<Versioned<T>>> {
    let Some(record) = store.get(key).await? else {
        return Ok(None);
    };
    let body = decode(record.body, &describe(key))?;
    Ok(Some(Versioned {
        body,
        version: record.version,
    }))
}

/// Every record of a kind in a scope as `(name, decoded body)`; each
/// decode error is kept so the caller decides to skip or to fail.
pub async fn list<T: DeserializeOwned>(
    store: &dyn EntityStore,
    org: &str,
    scope: &Scope,
    kind: EntityKind,
) -> StoreResult<Vec<(String, StoreResult<T>)>> {
    let records = store.list(org, scope, kind).await?;
    let decoded = records.into_iter().map(|r| {
        let what = format!("{kind:?} {}", r.key.name);
        (r.key.name, decode(r.body, &what))
    });
    Ok(decoded.collect())
}

/// Write `body` if the record is as `expected`; the new version.
pub async fn put<T: Serialize>(
    store: &dyn EntityStore,
    key: &EntityKey,
    body: &T,
    expected: Expected,
) -> StoreResult<u64> {
    store.put(key, encode(body)?, expected).await
}

/// Create or replace, whichever the record's current state calls for.
pub async fn upsert<T: Serialize>(
    store: &dyn EntityStore,
    key: &EntityKey,
    body: &T,
) -> StoreResult<u64> {
    let current = store.get(key).await?;
    let expected = current.map_or(Expected::Absent, |r| Expected::Version(r.version));
    put(store, key, body, expected).await
}
