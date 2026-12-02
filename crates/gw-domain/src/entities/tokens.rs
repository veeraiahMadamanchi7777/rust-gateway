//! Reading and writing the OAuth token records (access tokens, refresh
//! tokens, authorization codes) in the `TokenStore` of the services.
//! Each record is purged a while after it expires (the store's purge
//! delay, three days by default); an access token issued with a refresh
//! token is kept as long as the refresh token, so that a refresh can
//! still see whether the access token was revoked.

use super::{AccessToken, AuthorizationCode, RefreshToken};
use gw_core::ports::{StoreError, StoreResult, TokenEntry, TokenFilter, TokenKind};
use gw_core::Services;
use serde::de::DeserializeOwned;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Longer tokens are stored under a digest.
const MAX_NAME: usize = 128;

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

/// An expiry in epoch milliseconds; zero or negative never expires.
fn expiry(millis: i64) -> Option<SystemTime> {
    (millis > 0).then(|| UNIX_EPOCH + Duration::from_millis(millis as u64))
}

/// Who a token was issued to, and when it expires.
struct Owner<'a> {
    app_id: &'a str,
    end_user: &'a str,
    expires: Option<SystemTime>,
}

async fn load<T: DeserializeOwned>(
    services: &Services,
    kind: TokenKind,
    token: &str,
) -> StoreResult<Option<T>> {
    if token.is_empty() {
        return Ok(None);
    }
    let org = &services.organization;
    let Some(body) = services.tokens.get(org, kind, &name_of(token)).await? else {
        return Ok(None);
    };
    let decoded = serde_json::from_slice(&body);
    decoded
        .map(Some)
        .map_err(|e| StoreError::Invalid(format!("{kind:?} token: {e}")))
}

async fn save<T: Serialize>(
    services: &Services,
    kind: TokenKind,
    token: &str,
    record: &T,
    owner: Owner<'_>,
) -> StoreResult<()> {
    let body = serde_json::to_vec(record).map_err(|e| StoreError::Invalid(e.to_string()))?;
    let entry = TokenEntry {
        body,
        app_id: owner.app_id.to_string(),
        end_user: owner.end_user.to_string(),
        expires: owner.expires,
    };
    let org = &services.organization;
    services.tokens.put(org, kind, &name_of(token), entry).await
}

async fn delete(services: &Services, kind: TokenKind, token: &str) -> StoreResult<bool> {
    match token.is_empty() {
        true => Ok(false),
        false => {
            let org = &services.organization;
            services.tokens.delete(org, kind, &name_of(token)).await
        }
    }
}

/// The tokens of `kind` issued to an app, or else to an end user.
async fn owned<T: DeserializeOwned>(
    services: &Services,
    kind: TokenKind,
    app_id: &str,
    end_user: &str,
) -> StoreResult<Vec<T>> {
    let filter = match app_id.is_empty() {
        false => TokenFilter::App(app_id),
        true => TokenFilter::EndUser(end_user),
    };
    let bodies = services
        .tokens
        .list(&services.organization, kind, filter)
        .await?;
    let decoded = bodies.iter().map(|body| serde_json::from_slice(body));
    Ok(decoded.filter_map(Result::ok).collect())
}

pub async fn access(services: &Services, token: &str) -> StoreResult<Option<AccessToken>> {
    load(services, TokenKind::Access, token).await
}

/// Kept until it expires, or as long as the refresh token issued with
/// it (which may never expire).
pub async fn save_access(services: &Services, token: &AccessToken) -> StoreResult<()> {
    let refresh_lives = !token.refresh_token.is_empty();
    let expires = match refresh_lives {
        true if token.refresh_expires_at <= 0 => None,
        true => expiry(token.expires_at.max(token.refresh_expires_at)),
        false => expiry(token.expires_at),
    };
    let owner = Owner {
        app_id: &token.app_id,
        end_user: &token.end_user,
        expires,
    };
    save(
        services,
        TokenKind::Access,
        &token.access_token,
        token,
        owner,
    )
    .await
}

pub async fn delete_access(services: &Services, token: &str) -> StoreResult<bool> {
    delete(services, TokenKind::Access, token).await
}

pub async fn refresh(services: &Services, token: &str) -> StoreResult<Option<RefreshToken>> {
    load(services, TokenKind::Refresh, token).await
}

pub async fn save_refresh(services: &Services, token: &RefreshToken) -> StoreResult<()> {
    let owner = Owner {
        app_id: &token.app_id,
        end_user: &token.end_user,
        expires: expiry(token.expires_at),
    };
    save(
        services,
        TokenKind::Refresh,
        &token.refresh_token,
        token,
        owner,
    )
    .await
}

pub async fn delete_refresh(services: &Services, token: &str) -> StoreResult<bool> {
    delete(services, TokenKind::Refresh, token).await
}

pub async fn code(services: &Services, code: &str) -> StoreResult<Option<AuthorizationCode>> {
    load(services, TokenKind::Code, code).await
}

pub async fn save_code(services: &Services, code: &AuthorizationCode) -> StoreResult<()> {
    let owner = Owner {
        app_id: &code.app_id,
        end_user: &code.end_user,
        // An authorization code always expires; never keep one forever.
        expires: Some(expiry(code.expires_at).unwrap_or(UNIX_EPOCH)),
    };
    save(services, TokenKind::Code, &code.code, code, owner).await
}

pub async fn delete_code(services: &Services, code: &str) -> StoreResult<bool> {
    delete(services, TokenKind::Code, code).await
}

/// The access tokens issued to the app `app_id`, or (when it is empty)
/// to the end user `end_user`. Used by RevokeOAuthV2.
pub async fn access_of(
    services: &Services,
    app_id: &str,
    end_user: &str,
) -> StoreResult<Vec<AccessToken>> {
    owned(services, TokenKind::Access, app_id, end_user).await
}

/// The refresh tokens issued to an app or an end user (see [`access_of`]).
pub async fn refresh_of(
    services: &Services,
    app_id: &str,
    end_user: &str,
) -> StoreResult<Vec<RefreshToken>> {
    owned(services, TokenKind::Refresh, app_id, end_user).await
}
