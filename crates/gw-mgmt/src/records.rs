//! Typed reads and versioned writes of entity records. Every write states
//! what it expects to find: a create fails if the record exists, an
//! update fails if another writer changed the record since it was read.

use crate::error::{ApiError, ApiResult};
use gw_core::ports::{EntityKey, EntityKind, EntityStore, Expected, Scope, StoreError};
use serde::de::DeserializeOwned;
use serde::Serialize;

/// A record read for an update: its body and the version to expect.
pub struct Versioned<T> {
    pub body: T,
    pub version: u64,
}

fn describe(key: &EntityKey) -> String {
    format!("{:?} {}", key.kind, key.name)
}

fn to_json<T: Serialize>(body: &T) -> ApiResult<serde_json::Value> {
    serde_json::to_value(body).map_err(|e| ApiError::invalid(e.to_string()))
}

pub async fn find<T: DeserializeOwned>(
    store: &dyn EntityStore,
    key: &EntityKey,
) -> ApiResult<Option<Versioned<T>>> {
    let Some(record) = store.get(key).await? else {
        return Ok(None);
    };
    let body = serde_json::from_value(record.body)
        .map_err(|e| ApiError::from(StoreError::Invalid(format!("{}: {e}", describe(key)))))?;
    Ok(Some(Versioned {
        body,
        version: record.version,
    }))
}

pub async fn get<T: DeserializeOwned>(
    store: &dyn EntityStore,
    key: &EntityKey,
) -> ApiResult<Versioned<T>> {
    find(store, key)
        .await?
        .ok_or_else(|| ApiError::not_found(describe(key)))
}

pub async fn list<T: DeserializeOwned>(
    store: &dyn EntityStore,
    org: &str,
    scope: &Scope,
    kind: EntityKind,
) -> ApiResult<Vec<T>> {
    let records = store.list(org, scope, kind).await?;
    let decoded = records.into_iter().map(|r| serde_json::from_value(r.body));
    Ok(decoded.filter_map(Result::ok).collect())
}

/// Create only; `409 ALREADY_EXISTS` when the record is there.
pub async fn create<T: Serialize>(
    store: &dyn EntityStore,
    key: &EntityKey,
    body: &T,
) -> ApiResult<u64> {
    match store.put(key, to_json(body)?, Expected::Absent).await {
        Err(StoreError::Conflict { .. }) => Err(ApiError::exists(describe(key))),
        other => Ok(other?),
    }
}

/// Write over the version that was read; `409` if it changed since.
pub async fn update<T: Serialize>(
    store: &dyn EntityStore,
    key: &EntityKey,
    body: &T,
    version: u64,
) -> ApiResult<u64> {
    Ok(store
        .put(key, to_json(body)?, Expected::Version(version))
        .await?)
}

/// Create or replace, whichever the record's current state calls for.
pub async fn upsert<T: Serialize>(
    store: &dyn EntityStore,
    key: &EntityKey,
    body: &T,
) -> ApiResult<u64> {
    let current = store.get(key).await?;
    let expected = current.map_or(Expected::Absent, |r| Expected::Version(r.version));
    Ok(store.put(key, to_json(body)?, expected).await?)
}

pub async fn delete(store: &dyn EntityStore, key: &EntityKey) -> ApiResult<()> {
    match store.delete(key).await? {
        true => Ok(()),
        false => Err(ApiError::not_found(describe(key))),
    }
}
