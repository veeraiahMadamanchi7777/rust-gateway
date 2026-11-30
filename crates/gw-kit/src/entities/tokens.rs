//! Reading and writing the OAuth token records (access tokens, refresh
//! tokens, authorization codes), which share `EntityKind::AccessToken`
//! and are told apart by their record name prefix.

use super::{AccessToken, AuthorizationCode, RefreshToken, CODE_PREFIX, REFRESH_PREFIX};
use gw_core::ports::{EntityKind, Scope, StoreResult};
use gw_core::Services;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

const KIND: EntityKind = EntityKind::AccessToken;
/// Longer tokens are stored under a digest.
const MAX_NAME: usize = 128;

fn refresh_name(token: &str) -> String {
    format!("{REFRESH_PREFIX}{}", name_of(token))
}

fn code_name(code: &str) -> String {
    format!("{CODE_PREFIX}{}", name_of(code))
}

/// A token value that would read another kind of record is no token.
fn plain(token: &str) -> bool {
    !token.is_empty() && !token.starts_with(REFRESH_PREFIX) && !token.starts_with(CODE_PREFIX)
}

/// The record name of a token. A long token (a third-party token may
/// be up to 2 KB) is stored under its SHA-256 instead.
fn name_of(token: &str) -> String {
    if token.len() <= MAX_NAME {
        return token.to_string();
    }
    let digest = Sha256::digest(token.as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("sha256-{hex}")
}

pub async fn access(services: &Services, token: &str) -> StoreResult<Option<AccessToken>> {
    if !plain(token) {
        return Ok(None);
    }
    super::load(services, KIND, &name_of(token)).await
}

pub async fn save_access(services: &Services, token: &AccessToken) -> StoreResult<()> {
    super::save(services, KIND, &name_of(&token.access_token), token).await
}

pub async fn delete_access(services: &Services, token: &str) -> StoreResult<bool> {
    match plain(token) {
        true => super::delete(services, KIND, &name_of(token)).await,
        false => Ok(false),
    }
}

pub async fn refresh(services: &Services, token: &str) -> StoreResult<Option<RefreshToken>> {
    if token.is_empty() {
        return Ok(None);
    }
    super::load(services, KIND, &refresh_name(token)).await
}

pub async fn save_refresh(services: &Services, token: &RefreshToken) -> StoreResult<()> {
    super::save(services, KIND, &refresh_name(&token.refresh_token), token).await
}

pub async fn delete_refresh(services: &Services, token: &str) -> StoreResult<bool> {
    super::delete(services, KIND, &refresh_name(token)).await
}

pub async fn code(services: &Services, code: &str) -> StoreResult<Option<AuthorizationCode>> {
    if code.is_empty() {
        return Ok(None);
    }
    super::load(services, KIND, &code_name(code)).await
}

pub async fn save_code(services: &Services, code: &AuthorizationCode) -> StoreResult<()> {
    super::save(services, KIND, &code_name(&code.code), code).await
}

pub async fn delete_code(services: &Services, code: &str) -> StoreResult<bool> {
    super::delete(services, KIND, &code_name(code)).await
}

/// Every token record whose name passes `wanted`, decoded.
async fn scan<T: DeserializeOwned>(
    services: &Services,
    wanted: fn(&str) -> bool,
) -> StoreResult<Vec<T>> {
    let store = services.entities.as_ref();
    let org = &services.organization;
    let records = store.list(org, &Scope::Organization, KIND).await?;
    let chosen = records.into_iter().filter(|r| wanted(&r.key.name));
    let decoded = chosen.map(|r| serde_json::from_value(r.body));
    Ok(decoded.filter_map(Result::ok).collect())
}

/// Every stored access token. A scan of all token records: used by
/// RevokeOAuthV2, which revokes by app or end user.
pub async fn all_access(services: &Services) -> StoreResult<Vec<AccessToken>> {
    scan(services, plain).await
}

/// Every stored refresh token (see [`all_access`]).
pub async fn all_refresh(services: &Services) -> StoreResult<Vec<RefreshToken>> {
    scan(services, |name| name.starts_with(REFRESH_PREFIX)).await
}
