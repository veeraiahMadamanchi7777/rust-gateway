//! InvalidateToken and ValidateToken: revoke a token, or approve a
//! revoked one again. `cascade` carries the change to the other token
//! of the pair.

use super::config::{OAuthConfig, Operation, TokenSpec};
use super::faults::{self, denied, refuse};
use super::issue::now_millis;
use super::{params, Outcome};
use gw_core::{MessageContext, Services};
use gw_domain::entities::tokens;

/// The reason recorded on a token revoked by InvalidateToken.
const REVOKED: &str = "TOKEN_REVOKED";

/// The status to give, and the reason that goes with it.
fn change(operation: Operation) -> (&'static str, &'static str) {
    match operation {
        Operation::Validate => ("approved", ""),
        _ => ("revoked", REVOKED),
    }
}

/// Set the status of an access token; false when there is none.
async fn set_access(
    services: &Services,
    token: &str,
    operation: Operation,
) -> Outcome<Option<String>> {
    let Some(mut access) = tokens::access(services, token).await? else {
        return Ok(Ok(None));
    };
    if access.expires_at <= now_millis(services) {
        return Ok(Err(denied(faults::ACCESS_TOKEN_EXPIRED)));
    }
    let (status, reason) = change(operation);
    access.status = status.into();
    access.revoke_reason = reason.into();
    tokens::save_access(services, &access).await?;
    Ok(Ok(Some(access.refresh_token)))
}

/// Set the status of a refresh token; the access token it belongs to
/// is returned, or `None` when there is no such refresh token. A refresh
/// token issued with a JWT access token is refused: only RevokeOAuthV2
/// can revoke it.
async fn set_refresh(
    services: &Services,
    token: &str,
    operation: Operation,
) -> Outcome<Option<String>> {
    let Some(mut refresh) = tokens::refresh(services, token).await? else {
        return Ok(Ok(None));
    };
    if refresh.jwt_access_token {
        return Ok(Err(denied(faults::UNKNOWN_REFRESH_TOKEN)));
    }
    let (status, reason) = change(operation);
    refresh.status = status.into();
    refresh.revoke_reason = reason.into();
    tokens::save_refresh(services, &refresh).await?;
    Ok(Ok(Some(refresh.access_token)))
}

async fn apply(
    services: &Services,
    spec: &TokenSpec,
    token: &str,
    operation: Operation,
) -> Outcome<()> {
    if spec.kind == "refreshtoken" {
        // A refresh token; when there is none by that name, an access token.
        if let Some(access) = attempt!(set_refresh(services, token, operation).await?) {
            if spec.cascade {
                attempt!(set_access(services, &access, operation).await?);
            }
            return Ok(Ok(()));
        }
        let found = attempt!(set_access(services, token, operation).await?);
        return Ok(found
            .map(|_| ())
            .ok_or_else(|| denied(faults::UNKNOWN_REFRESH_TOKEN)));
    }
    let Some(refresh) = attempt!(set_access(services, token, operation).await?) else {
        return Ok(Err(denied(faults::UNKNOWN_ACCESS_TOKEN)));
    };
    if spec.cascade {
        attempt!(set_refresh(services, &refresh, operation).await?);
    }
    Ok(Ok(()))
}

pub async fn run(
    config: &OAuthConfig,
    ctx: &mut MessageContext,
    services: &Services,
) -> Outcome<()> {
    for spec in &config.tokens {
        if !matches!(spec.kind.as_str(), "accesstoken" | "refreshtoken") {
            return Ok(Err(refuse(faults::INVALID_TOKEN_TYPE, &spec.kind)));
        }
        let Some(token) = params::variable(ctx, &spec.variable) else {
            return Ok(Err(refuse(faults::FAILED_TO_RESOLVE_TOKEN, &spec.variable)));
        };
        attempt!(apply(services, spec, &token, config.operation).await?);
    }
    Ok(Ok(()))
}
