//! VerifyAccessToken: checks a bearer token, then the app, developer and
//! API product behind it, exactly as VerifyAPIKey does for a key.

use super::config::OAuthConfig;
use super::faults::{self, denied, refuse, Refusal};
use super::issue::now_millis;
use crate::security::consumer::Consumer;
use crate::security::entities::{self, AccessToken};
use crate::security::product_match::{self, RequestTarget};
use crate::security::{consumer_vars, faults as key_faults};
use gw_core::ports::{EntityKind, StoreResult};
use gw_core::{Fault, MessageContext, Services};
use gw_kit::{store_fault, CredentialSource};

/// The token the request presents.
fn presented(ctx: &MessageContext, config: &OAuthConfig) -> Result<String, Refusal> {
    match &config.locations.access_token {
        Some(variable) => CredentialSource::variable(variable)
            .read(ctx)
            .ok_or_else(|| refuse(faults::FAILED_TO_RESOLVE_ACCESS_TOKEN, variable)),
        None => {
            let source = CredentialSource::Scheme {
                header: "Authorization".into(),
                scheme: config.access_token_prefix.clone(),
            };
            source
                .read(ctx)
                .ok_or_else(|| denied(faults::INVALID_ACCESS_TOKEN))
        }
    }
}

/// The stored token, when it is approved, unexpired and in scope.
fn usable(
    token: Option<AccessToken>,
    config: &OAuthConfig,
    now: i64,
) -> Result<AccessToken, Refusal> {
    let token = token.ok_or_else(|| denied(faults::UNKNOWN_ACCESS_TOKEN))?;
    if token.status != "approved" {
        return Err(denied(faults::ACCESS_TOKEN_NOT_APPROVED));
    }
    if token.expires_at <= now {
        return Err(denied(faults::ACCESS_TOKEN_EXPIRED));
    }
    let required = &config.required_scopes;
    let granted: Vec<&str> = token.scope.split_whitespace().collect();
    if !required.is_empty() && !required.iter().any(|s| granted.contains(&s.as_str())) {
        return Err(refuse(faults::INSUFFICIENT_SCOPE, required.join(" ")));
    }
    Ok(token)
}

fn set_token_variables(ctx: &mut MessageContext, token: &AccessToken, org: &str, now: i64) {
    let expires_in = ((token.expires_at - now) / 1000).to_string();
    let issued_at = token.issued_at.to_string();
    let values = [
        ("organization_name", org),
        ("access_token", token.access_token.as_str()),
        ("token_type", token.token_type.as_str()),
        ("grant_type", token.grant_type.as_str()),
        ("status", token.status.as_str()),
        ("scope", token.scope.as_str()),
        ("issued_at", issued_at.as_str()),
        ("expires_in", expires_in.as_str()),
    ];
    for (name, value) in values {
        ctx.set(name, value);
    }
    for (name, value) in &token.attributes {
        ctx.set(&format!("accesstoken.{name}"), value.as_str());
    }
}

async fn verify(
    config: &OAuthConfig,
    ctx: &mut MessageContext,
    services: &Services,
) -> StoreResult<Result<(), Refusal>> {
    let now = now_millis(services);
    let presented = match presented(ctx, config) {
        Ok(presented) => presented,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let stored =
        entities::load::<AccessToken>(services, EntityKind::AccessToken, &presented).await?;
    let token = match usable(stored, config, now) {
        Ok(token) => token,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let consumer = match Consumer::find(services, &token.client_id).await? {
        Ok(consumer) => consumer,
        Err(spec) => return Ok(Err(denied(spec))),
    };
    let target = RequestTarget::of(ctx, services);
    let products = &consumer.credential.api_products;
    let authorized = match product_match::authorize(services, products, &target).await? {
        Ok(authorized) => authorized,
        Err(spec) if spec == key_faults::MISSING_PRODUCT_ASSOCIATION => {
            return Ok(Err(denied(faults::APIPRODUCT_DOESNOT_EXIST)))
        }
        Err(_) => return Ok(Err(denied(faults::NO_PRODUCT_MATCH))),
    };
    set_token_variables(ctx, &token, &services.organization, now);
    consumer_vars::set_consumer(ctx, "", &consumer);
    consumer_vars::set_product(ctx, "", &token.client_id, &target, &authorized);
    Ok(Ok(()))
}

pub async fn execute(config: &OAuthConfig, ctx: &mut MessageContext) -> Result<(), Fault> {
    let services = ctx.services()?;
    let verified = verify(config, ctx, &services).await;
    match verified.map_err(|e| store_fault(&config.name, e))? {
        Ok(()) => Ok(()),
        Err(refusal) => Err(refusal.into_fault(ctx, &config.name, false)),
    }
}
