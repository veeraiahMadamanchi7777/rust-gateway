//! The consumer records shared by the security policies (VerifyAPIKey,
//! OAuthV2), AccessEntity and the management API: one shape, Apigee's
//! management API JSON (`Developer`, `DeveloperApp` with its
//! `DeveloperAppKey`s nested under `credentials`, `ApiProduct`). Unknown
//! fields are ignored and missing ones take their default, so records
//! written by Apigee tooling load. All records live in
//! `Scope::Organization`.
//!
//! | `EntityKind`  | Record name            | Type             |
//! |---------------|------------------------|------------------|
//! | `Developer`   | the developer id       | [`Developer`]    |
//! | `App`         | the app id             | [`App`]          |
//! | `Credential`  | the consumer key       | [`KeyIndex`]     |
//! | `ApiProduct`  | the product name       | [`ApiProduct`]   |
//! | `AccessToken` | the access token       | [`AccessToken`]  |
//! | `AccessToken` | `refresh:` + the token | [`RefreshToken`] |
//! | `AccessToken` | `code:` + the code     | [`AuthorizationCode`] |
//!
//! The three token records are read and written with [`tokens`]. JWT
//! access tokens are not stored (they cannot be revoked); the refresh
//! token issued with one is, flagged `jwtAccessToken`.
//!
//! How a request is authorized: key -> `KeyIndex` -> `App` (the key's
//! credential is in its `credentials`) -> `Developer` (`developerId`),
//! then each approved product of the credential is matched against the
//! request. Write apps with [`save_app`] so the index stays in step.

mod consumer;
mod keys;
mod keystore;
mod lenient;
mod product;
mod token;
pub mod tokens;
mod within;

pub use consumer::{App, Attribute, Credential, Developer, KeyIndex, ProductRef};
pub use keys::{delete_app, find_key, save_app, save_app_with};
pub use keystore::{Keystore, KeystoreAlias, Reference, TlsStores};
pub use product::{ApiProduct, Operation, OperationConfig, OperationGroup, OperationQuota};
pub use token::{AccessToken, RefreshToken, REFRESH_PREFIX};
pub use token::{AuthorizationCode, CODE_PREFIX};
pub use within::{find_key_within, load_from_within, load_within};

use gw_core::ports::{
    EntityKey, EntityKind, EntityStore, Expected, Scope, StoreError, StoreResult,
};
use gw_core::Services;
use serde::de::DeserializeOwned;
use serde::Serialize;

/// The key of an organization-level consumer record.
pub fn key(org: &str, kind: EntityKind, name: &str) -> EntityKey {
    EntityKey::new(org, Scope::Organization, kind, name)
}

/// Decode a record body, naming the record in the error.
pub fn decode<T: DeserializeOwned>(body: serde_json::Value, what: &str) -> StoreResult<T> {
    serde_json::from_value(body).map_err(|e| StoreError::Invalid(format!("{what}: {e}")))
}

/// Load and decode one record; `None` when it does not exist.
pub async fn load_from<T: DeserializeOwned>(
    store: &dyn EntityStore,
    org: &str,
    kind: EntityKind,
    name: &str,
) -> StoreResult<Option<T>> {
    let Some(record) = store.get(&key(org, kind, name)).await? else {
        return Ok(None);
    };
    decode(record.body, &format!("{kind:?} {name}")).map(Some)
}

/// Every record of a kind, decoded; records that do not decode are skipped.
pub async fn list_from<T: DeserializeOwned>(
    store: &dyn EntityStore,
    org: &str,
    kind: EntityKind,
) -> StoreResult<Vec<T>> {
    let records = store.list(org, &Scope::Organization, kind).await?;
    let decoded = records.into_iter().map(|r| serde_json::from_value(r.body));
    Ok(decoded.filter_map(Result::ok).collect())
}

pub async fn save_to<T: Serialize>(
    store: &dyn EntityStore,
    org: &str,
    kind: EntityKind,
    name: &str,
    record: &T,
) -> StoreResult<()> {
    let body = serde_json::to_value(record).map_err(|e| StoreError::Invalid(e.to_string()))?;
    let key = key(org, kind, name);
    store.put(&key, body, Expected::Any).await.map(|_| ())
}

pub async fn delete_from(
    store: &dyn EntityStore,
    org: &str,
    kind: EntityKind,
    name: &str,
) -> StoreResult<bool> {
    store.delete(&key(org, kind, name)).await
}

/// [`load_from`] for the organization of `services`.
pub async fn load<T: DeserializeOwned>(
    services: &Services,
    kind: EntityKind,
    name: &str,
) -> StoreResult<Option<T>> {
    load_from(
        services.entities.as_ref(),
        &services.organization,
        kind,
        name,
    )
    .await
}

pub async fn save<T: Serialize>(
    services: &Services,
    kind: EntityKind,
    name: &str,
    record: &T,
) -> StoreResult<()> {
    save_to(
        services.entities.as_ref(),
        &services.organization,
        kind,
        name,
        record,
    )
    .await
}

pub async fn delete(services: &Services, kind: EntityKind, name: &str) -> StoreResult<bool> {
    delete_from(
        services.entities.as_ref(),
        &services.organization,
        kind,
        name,
    )
    .await
}
