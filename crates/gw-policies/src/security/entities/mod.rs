//! The JSON shape of the consumer records the security policies read from
//! `Services::entities`. The management API writes these records; the
//! policies only read them (OAuthV2 also writes `AccessToken` records).
//!
//! The shapes follow Apigee's API resources (`DeveloperAppKey`,
//! `DeveloperApp`, `Developer`, `ApiProduct`), flattened so each record
//! can be fetched by one key. All records live in `Scope::Organization`.
//! Field names are camelCase; unknown fields are ignored and missing
//! fields take their default, so records written by Apigee tooling load.
//!
//! | `EntityKind`  | Record name            | Type            |
//! |---------------|------------------------|-----------------|
//! | `Credential`  | the consumer key       | [`Credential`]  |
//! | `App`         | the app id             | [`App`]         |
//! | `Developer`   | the developer id       | [`Developer`]   |
//! | `ApiProduct`  | the product name       | [`ApiProduct`]  |
//! | `AccessToken` | the access token       | [`AccessToken`] |
//! | `AccessToken` | `refresh:` + the token | [`RefreshToken`] |
//!
//! How a request is authorized: key or token -> `Credential` -> `App`
//! (`appId`) -> `Developer` (`developerId`), then each approved entry of
//! the credential's `apiProducts` is loaded and matched against the
//! request (see `product_match`).

mod consumer;
mod product;
mod token;

pub use consumer::{App, Attribute, Credential, Developer, ProductRef};
pub use product::{ApiProduct, Operation, OperationConfig, OperationGroup, OperationQuota};
pub use token::{AccessToken, RefreshToken, REFRESH_PREFIX};

use gw_core::ports::{EntityKey, EntityKind, Expected, Scope, StoreError, StoreResult};
use gw_core::Services;
use serde::de::DeserializeOwned;
use serde::Serialize;

fn key(services: &Services, kind: EntityKind, name: &str) -> EntityKey {
    EntityKey::new(&services.organization, Scope::Organization, kind, name)
}

/// Load and decode one record; `None` when it does not exist.
pub async fn load<T: DeserializeOwned>(
    services: &Services,
    kind: EntityKind,
    name: &str,
) -> StoreResult<Option<T>> {
    let Some(record) = services.entities.get(&key(services, kind, name)).await? else {
        return Ok(None);
    };
    let decoded = serde_json::from_value(record.body);
    decoded
        .map(Some)
        .map_err(|e| StoreError::Invalid(format!("{kind:?} {name}: {e}")))
}

pub async fn save<T: Serialize>(
    services: &Services,
    kind: EntityKind,
    name: &str,
    record: &T,
) -> StoreResult<()> {
    let body = serde_json::to_value(record).map_err(|e| StoreError::Invalid(e.to_string()))?;
    let key = key(services, kind, name);
    services
        .entities
        .put(&key, body, Expected::Any)
        .await
        .map(|_| ())
}

pub async fn delete(services: &Services, kind: EntityKind, name: &str) -> StoreResult<bool> {
    services.entities.delete(&key(services, kind, name)).await
}
