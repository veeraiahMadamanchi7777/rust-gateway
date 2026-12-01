//! VerifyAccessToken: checks a bearer token (opaque, or a JWT access
//! token), then the app, developer and API product behind it, exactly
//! as VerifyAPIKey does for a key.

use super::config::OAuthConfig;
use super::faults::{self, denied, refuse, Refusal};
use super::issue::now_millis;
use super::{jwt_token, params, scopes, Outcome};
use crate::security::consumer::Consumer;
use crate::security::product_match::{self, RequestTarget};
use crate::security::{consumer_vars, faults as key_faults};
use gw_core::{MessageContext, Services};
use gw_domain::entities::{tokens, AccessToken};
use gw_kit::CredentialSource;

/// The token in the variable `<AccessToken>` names. It is the whole
/// value, unless `<AccessTokenPrefix>` names a prefix to strip.
fn from_variable(
    ctx: &MessageContext,
    config: &OAuthConfig,
    variable: &str,
) -> Result<String, Refusal> {
    let unresolved = || refuse(faults::FAILED_TO_RESOLVE_ACCESS_TOKEN, variable);
    let value = params::variable(ctx, variable).ok_or_else(unresolved)?;
    let Some(prefix) = &config.access_token_prefix else {
        return Ok(value);
    };
    let stripped = value
        .strip_prefix(prefix.as_str())
        .and_then(|r| r.strip_prefix(' '));
    let stripped = stripped.map(|token| token.trim().to_string());
    stripped.ok_or_else(|| denied(faults::INVALID_ACCESS_TOKEN))
}

/// The token the request presents: by default a bearer token in the
/// `Authorization` header.
fn presented(ctx: &MessageContext, config: &OAuthConfig) -> Result<String, Refusal> {
    match &config.locations.access_token {
        Some(variable) => from_variable(ctx, config, variable),
        None => {
            let bearer = CredentialSource::bearer().read(ctx);
            bearer.ok_or_else(|| denied(faults::INVALID_ACCESS_TOKEN))
        }
    }
}

/// The token, when it is approved, unexpired and in scope.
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

pub async fn run(
    config: &OAuthConfig,
    ctx: &mut MessageContext,
    services: &Services,
) -> Outcome<()> {
    let now = now_millis(services);
    let presented = attempt!(presented(ctx, config));
    let stored = match &config.jwt {
        Some(jwt) => Some(attempt!(jwt_token::verify(ctx, jwt, &presented))),
        None => tokens::access(services, &presented).await?,
    };
    let token = attempt!(usable(stored, config, now));
    let max_age = Some(config.cache_expiry.max_age(ctx));
    let consumer = match Consumer::find_within(services, &token.client_id, max_age).await? {
        Ok(consumer) => consumer,
        Err(spec) => return Ok(Err(denied(spec))),
    };
    let target = RequestTarget::of(ctx, services);
    let products = &consumer.credential.api_products;
    let authorized = product_match::authorize_within(services, products, &target, max_age);
    let authorized = match authorized.await? {
        Ok(authorized) => authorized,
        Err(spec) if spec == key_faults::MISSING_PRODUCT_ASSOCIATION => {
            return Ok(Err(denied(faults::APIPRODUCT_DOESNOT_EXIST)))
        }
        Err(_) => return Ok(Err(denied(faults::NO_PRODUCT_MATCH))),
    };
    // After the product match; the fault is assumed (the page names none).
    let recognized = scopes::recognized_within(services, &consumer, max_age).await?;
    if !scopes::still_recognized(&recognized, &token.scope) {
        return Ok(Err(denied(faults::NO_PRODUCT_MATCH)));
    }
    set_token_variables(ctx, &token, &services.organization, now);
    consumer_vars::set_consumer(ctx, "", &consumer);
    consumer_vars::set_product(ctx, "", &token.client_id, &target, &authorized);
    Ok(Ok(()))
}
