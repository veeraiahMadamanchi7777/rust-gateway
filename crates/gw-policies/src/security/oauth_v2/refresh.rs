//! RefreshAccessToken: exchanges a refresh token for a new access token.
//! The refresh token is replaced too, unless `<ReuseRefreshToken>` keeps
//! it until it expires.

use super::client::authenticate;
use super::config::OAuthConfig;
use super::faults::{
    self, invalid, invalid_refresh_token, refresh_token_expired, refuse, required, Refusal,
};
use super::generate::requested_scope;
use super::issue::{issue, now_millis, Grant};
use super::{params, report, Outcome};
use gw_core::{MessageContext, Services};
use gw_domain::entities::{tokens, RefreshToken};

/// The refresh token of the request, as a stored and still usable record.
async fn presented(
    ctx: &MessageContext,
    services: &Services,
    config: &OAuthConfig,
    client_id: &str,
) -> Outcome<RefreshToken> {
    let location = &config.locations.refresh_token;
    let Some(token) = params::parameter(ctx, location, "refresh_token") else {
        return Ok(Err(match location {
            Some(variable) => refuse(faults::FAILED_TO_RESOLVE_REFRESH_TOKEN, variable),
            None => required("refresh_token"),
        }));
    };
    let record = tokens::refresh(services, &token).await?;
    let usable = |r: &RefreshToken| r.client_id == client_id && r.status == "approved";
    let Some(record) = record.filter(usable) else {
        return Ok(Err(invalid_refresh_token()));
    };
    if record.expires_at > 0 && record.expires_at <= now_millis(services) {
        return Ok(Err(refresh_token_expired()));
    }
    // A refresh token whose access token was revoked with InvalidateToken
    // cannot refresh it.
    let access = tokens::access(services, &record.access_token).await?;
    Ok(
        match access.is_some_and(|a| a.revoke_reason == "TOKEN_REVOKED") {
            true => Err(invalid_refresh_token()),
            false => Ok(record),
        },
    )
}

/// The scopes of the new token: those of the old one, or the subset
/// the request asks for.
fn scope(
    ctx: &MessageContext,
    config: &OAuthConfig,
    old: &RefreshToken,
) -> Result<String, Refusal> {
    let Some(requested) = requested_scope(ctx, config) else {
        return Ok(old.scope.clone());
    };
    let held: Vec<&str> = old.scope.split_whitespace().collect();
    match requested.split_whitespace().all(|s| held.contains(&s)) {
        true => Ok(requested),
        false => Err(invalid("Invalid Scope")),
    }
}

pub async fn run(
    config: &OAuthConfig,
    ctx: &mut MessageContext,
    services: &Services,
) -> Outcome<()> {
    let consumer = attempt!(authenticate(ctx, services, config).await?);
    let client_id = consumer.credential.consumer_key.clone();
    let old = attempt!(presented(ctx, services, config, &client_id).await?);
    let grant = Grant {
        grant_type: "refresh_token".into(),
        scope: attempt!(scope(ctx, config, &old)),
        end_user: old.end_user.clone(),
        attributes: old.attributes.clone(),
        with_refresh_token: true,
        refresh_count: old.refresh_count + 1,
        reuse: config.reuse_refresh_token.then(|| old.clone()),
    };
    let issued = attempt!(issue(ctx, services, config, &consumer, grant).await?);
    // The old access token is used up, and so is the old refresh token
    // unless it is reused.
    tokens::delete_access(services, &old.access_token).await?;
    if !config.reuse_refresh_token {
        tokens::delete_refresh(services, &old.refresh_token).await?;
    }
    report::report(ctx, config, &consumer, &issued);
    Ok(Ok(()))
}
