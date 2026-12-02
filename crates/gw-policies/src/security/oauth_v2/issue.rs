//! Issuing tokens: creating the access token (opaque, a JWT, or one
//! made elsewhere) and its refresh token, and storing the records.

use super::config::OAuthConfig;
use super::faults::Refusal;
use super::{jwt_token, params};
use crate::security::consumer::Consumer;
use gw_core::ports::StoreResult;
use gw_core::{MessageContext, Services};
use gw_domain::entities::{tokens, AccessToken, RefreshToken};
use std::collections::BTreeMap;
use std::time::UNIX_EPOCH;

/// What a new token is issued for.
#[derive(Default)]
pub struct Grant {
    pub grant_type: String,
    pub scope: String,
    pub end_user: String,
    pub attributes: BTreeMap<String, String>,
    pub with_refresh_token: bool,
    pub refresh_count: u32,
    /// A refresh token to keep (`<ReuseRefreshToken>`) instead of a new one.
    pub reuse: Option<RefreshToken>,
}

pub struct Issued {
    pub access: AccessToken,
    pub refresh: Option<RefreshToken>,
}

pub fn new_token() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

pub fn now_millis(services: &Services) -> i64 {
    let now = services.clock.now().duration_since(UNIX_EPOCH);
    now.unwrap_or_default().as_millis() as i64
}

/// A token made outside the gateway, when the policy names its variable.
fn external(ctx: &MessageContext, location: &Option<String>) -> Option<String> {
    location.as_ref().and_then(|v| params::variable(ctx, v))
}

fn refresh_for(
    ctx: &MessageContext,
    config: &OAuthConfig,
    access: &AccessToken,
    grant: &mut Grant,
) -> Option<(RefreshToken, bool)> {
    if let Some(mut kept) = grant.reuse.take() {
        kept.refresh_count = access.refresh_count;
        return Some((kept, true));
    }
    if !grant.with_refresh_token {
        return None;
    }
    let imported = external(ctx, &config.locations.external_refresh_token);
    let store = imported.is_none() || config.store_token;
    let refresh = RefreshToken {
        refresh_token: imported.unwrap_or_else(new_token),
        status: "approved".into(),
        client_id: access.client_id.clone(),
        issued_at: access.issued_at,
        expires_at: access.issued_at + config.refresh_lifetime(ctx),
        scope: access.scope.clone(),
        end_user: access.end_user.clone(),
        attributes: access.attributes.clone(),
        app_id: access.app_id.clone(),
        grant_type: grant.grant_type.clone(),
        jwt_access_token: config.jwt.is_some(),
        ..Default::default()
    };
    Some((refresh, store))
}

fn new_access(
    ctx: &MessageContext,
    config: &OAuthConfig,
    consumer: &Consumer,
    grant: &Grant,
    now: i64,
) -> AccessToken {
    let token_type = if config.rfc() {
        "Bearer"
    } else {
        "BearerToken"
    };
    AccessToken {
        access_token: new_token(),
        token_type: token_type.into(),
        status: "approved".into(),
        client_id: consumer.credential.consumer_key.clone(),
        issued_at: now,
        expires_at: now + config.lifetime(ctx),
        scope: grant.scope.clone(),
        grant_type: grant.grant_type.clone(),
        end_user: grant.end_user.clone(),
        refresh_count: grant.refresh_count,
        attributes: grant.attributes.clone(),
        app_id: consumer.app.app_id.clone(),
        ..Default::default()
    }
}

/// Create and store an access token (and a refresh token when granted).
pub async fn issue(
    ctx: &MessageContext,
    services: &Services,
    config: &OAuthConfig,
    consumer: &Consumer,
    mut grant: Grant,
) -> StoreResult<Result<Issued, Refusal>> {
    let mut access = new_access(ctx, config, consumer, &grant, now_millis(services));
    let imported = external(ctx, &config.locations.external_access_token);
    let mut store = imported.is_none() || config.store_token;
    if let Some(token) = imported {
        access.access_token = token;
    }
    if let Some(jwt) = &config.jwt {
        access.access_token = match jwt_token::sign(ctx, jwt, &access) {
            Ok(signed) => signed,
            Err(refusal) => return Ok(Err(refusal)),
        };
        store = false;
    }
    let refresh = refresh_for(ctx, config, &access, &mut grant);
    if let Some((refresh, _)) = &refresh {
        access.refresh_token = refresh.refresh_token.clone();
        access.refresh_expires_at = refresh.expires_at;
    }
    if store {
        tokens::save_access(services, &access).await?;
    }
    let mut kept = None;
    if let Some((mut refresh, store_refresh)) = refresh {
        refresh.access_token = if store {
            access.access_token.clone()
        } else {
            String::new()
        };
        if store_refresh {
            tokens::save_refresh(services, &refresh).await?;
        }
        kept = Some(refresh);
    }
    Ok(Ok(Issued {
        access,
        refresh: kept,
    }))
}
