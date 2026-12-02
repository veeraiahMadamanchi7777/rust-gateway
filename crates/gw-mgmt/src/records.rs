//! Typed reads and versioned writes of entity records, through
//! [`gw_domain::repo`]. Every write states what it expects to find: a
//! create fails if the record exists, an update fails if another writer
//! changed the record since it was read.

use crate::error::{ApiError, ApiResult};
use gw_core::ports::{EntityKey, EntityKind, EntityStore, Expected, Scope, StoreError};
use gw_domain::repo::{self, describe};
use serde::de::DeserializeOwned;
use serde::Serialize;

pub use gw_domain::repo::Versioned;

/// Encoding fails only on the caller's body: `400`, without the store's
/// error prefix.
fn to_json<T: Serialize>(body: &T) -> ApiResult<serde_json::Value> {
    serde_json::to_value(body).map_err(|e| ApiError::invalid(e.to_string()))
}

pub async fn find<T: DeserializeOwned>(
    store: &dyn EntityStore,
    key: &EntityKey,
) -> ApiResult<Option<Versioned<T>>> {
    Ok(repo::find(store, key).await?)
}

pub async fn get<T: DeserializeOwned>(
    store: &dyn EntityStore,
    key: &EntityKey,
) -> ApiResult<Versioned<T>> {
    find(store, key)
        .await?
        .ok_or_else(|| ApiError::not_found(describe(key)))
}

/// Records that do not decode are left out.
pub async fn list<T: DeserializeOwned>(
    store: &dyn EntityStore,
    org: &str,
    scope: &Scope,
    kind: EntityKind,
) -> ApiResult<Vec<T>> {
    let records = repo::list(store, org, scope, kind).await?;
    Ok(records.into_iter().filter_map(|(_, r)| r.ok()).collect())
}

/// Create only; `409 ALREADY_EXISTS` when the record is there.
pub async fn create<T: Serialize>(
    store: &dyn EntityStore,
    key: &EntityKey,
    body: &T,
) -> ApiResult<u64> {
    match repo::put(store, key, &to_json(body)?, Expected::Absent).await {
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
    let body = to_json(body)?;
    Ok(repo::put(store, key, &body, Expected::Version(version)).await?)
}

/// Create or replace, whichever the record's current state calls for.
pub async fn upsert<T: Serialize>(
    store: &dyn EntityStore,
    key: &EntityKey,
    body: &T,
) -> ApiResult<u64> {
    Ok(repo::upsert(store, key, &to_json(body)?).await?)
}

pub async fn delete(store: &dyn EntityStore, key: &EntityKey) -> ApiResult<()> {
    match store.delete(key).await? {
        true => Ok(()),
        false => Err(ApiError::not_found(describe(key))),
    }
}
