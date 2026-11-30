//! RefreshAccessToken: exchanges a refresh token for a new access token
//! and a new refresh token; the old pair stops working.

use super::client::{authenticate, parameter};
use super::config::OAuthConfig;
use super::faults::{self, denied, refuse, required, Refusal};
use super::issue::{issue, now_millis, report, Grant};
use crate::security::entities::{self, RefreshToken, REFRESH_PREFIX};
use gw_core::ports::{EntityKind, StoreResult};
use gw_core::{Fault, MessageContext, Services};
use gw_kit::store_fault;

/// The refresh token of the request, as a stored and still usable record.
async fn presented(
    ctx: &MessageContext,
    services: &Services,
    config: &OAuthConfig,
    client_id: &str,
) -> StoreResult<Result<RefreshToken, Refusal>> {
    let location = &config.locations.refresh_token;
    let Some(token) = parameter(ctx, location, "refresh_token") else {
        return Ok(Err(match location {
            Some(variable) => refuse(faults::FAILED_TO_RESOLVE_REFRESH_TOKEN, variable),
            None => required("refresh_token"),
        }));
    };
    let name = format!("{REFRESH_PREFIX}{token}");
    let record = entities::load::<RefreshToken>(services, EntityKind::AccessToken, &name).await?;
    let usable = |r: &RefreshToken| r.client_id == client_id && r.status == "approved";
    let Some(record) = record.filter(usable) else {
        return Ok(Err(denied(faults::INVALID_REFRESH_TOKEN)));
    };
    let expired = record.expires_at > 0 && record.expires_at <= now_millis(services);
    Ok(match expired {
        true => Err(denied(faults::REFRESH_TOKEN_EXPIRED)),
        false => Ok(record),
    })
}

pub async fn execute(config: &OAuthConfig, ctx: &mut MessageContext) -> Result<(), Fault> {
    let services = ctx.services()?;
    let unavailable = |e| store_fault(&config.name, e);
    let refused = |ctx: &mut MessageContext, refusal: Refusal| {
        refusal.into_fault(ctx, &config.name, config.generate_response)
    };
    let consumer = match authenticate(ctx, &services, config).await? {
        Ok(consumer) => consumer,
        Err(refusal) => return Err(refused(ctx, refusal)),
    };
    let client_id = consumer.credential.consumer_key.clone();
    let found = presented(ctx, &services, config, &client_id)
        .await
        .map_err(unavailable)?;
    let old = match found {
        Ok(old) => old,
        Err(refusal) => return Err(refused(ctx, refusal)),
    };
    let grant = Grant {
        grant_type: "refresh_token".into(),
        scope: old.scope.clone(),
        end_user: old.end_user.clone(),
        attributes: old.attributes.clone(),
        with_refresh_token: true,
        refresh_count: old.refresh_count + 1,
    };
    let issued = issue(ctx, &services, config, &client_id, grant)
        .await
        .map_err(unavailable)?;
    // The old pair is used up.
    let kind = EntityKind::AccessToken;
    let old_refresh = format!("{REFRESH_PREFIX}{}", old.refresh_token);
    entities::delete(&services, kind, &old_refresh)
        .await
        .map_err(unavailable)?;
    entities::delete(&services, kind, &old.access_token)
        .await
        .map_err(unavailable)?;
    report(ctx, config, &consumer, &issued);
    Ok(())
}
