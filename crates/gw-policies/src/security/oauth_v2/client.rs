//! Client authentication for the token operations: who is asking, and
//! is its secret right.

use super::config::OAuthConfig;
use super::faults::{self, denied, invalid_client, refuse, Refusal};
use super::params;
use crate::security::consumer::Consumer;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use gw_core::ports::StoreResult;
use gw_core::{MessageContext, Services, Variables};
use gw_kit::{form_param, strip_scheme};

/// Set to true by the proxy when it validated the client itself
/// (`<ExternalAuthorization>`).
const EXTERNAL_STATUS: &str = "oauth_external_authorization_status";

/// `id:secret` from an `Authorization: Basic` header.
fn basic(ctx: &MessageContext) -> Option<(String, String)> {
    let header = ctx.request.headers.get("Authorization")?;
    let decoded = STANDARD.decode(strip_scheme(header, "Basic")?).ok()?;
    let text = String::from_utf8(decoded).ok()?;
    let (id, secret) = text.split_once(':')?;
    Some((id.to_string(), secret.to_string()))
}

/// The client id and secret the request presents.
fn presented(
    ctx: &MessageContext,
    config: &OAuthConfig,
) -> Result<(String, Option<String>), Refusal> {
    let secret = || form_param(&ctx.request, "client_secret");
    if let Some(variable) = &config.locations.client_id {
        let id = params::variable(ctx, variable);
        let id = id.ok_or_else(|| refuse(faults::FAILED_TO_RESOLVE_CLIENT_ID, variable))?;
        return Ok((id, basic(ctx).map(|(_, s)| s).or_else(secret)));
    }
    if let Some((id, secret)) = basic(ctx) {
        return Ok((id, Some(secret)));
    }
    let id = params::parameter(ctx, &None, "client_id");
    let invalid = || invalid_client(config.generate_response, "ClientId is Invalid");
    Ok((id.ok_or_else(invalid)?, secret()))
}

/// True when the proxy vouches for the client's credentials.
fn externally_authorized(ctx: &MessageContext, config: &OAuthConfig) -> bool {
    let status = ctx.get(EXTERNAL_STATUS).map(|v| v.to_string());
    config.external_authorization && status.as_deref() == Some("true")
}

/// The consumer behind the request's client credentials.
pub async fn authenticate(
    ctx: &MessageContext,
    services: &Services,
    config: &OAuthConfig,
) -> StoreResult<Result<Consumer, Refusal>> {
    let (id, secret) = match presented(ctx, config) {
        Ok(found) => found,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let unknown = || invalid_client(config.generate_response, "ClientId is Invalid");
    let consumer = match Consumer::find(services, &id).await? {
        Ok(consumer) => consumer,
        Err(spec) if spec.name.contains("ApiKey") => return Ok(Err(unknown())),
        Err(spec) => return Ok(Err(denied(spec))),
    };
    let secret_matches = secret.as_deref() == Some(consumer.credential.consumer_secret.as_str());
    Ok(match secret_matches || externally_authorized(ctx, config) {
        true => Ok(consumer),
        false => Err(invalid_client(
            config.generate_response,
            "Client credentials are invalid",
        )),
    })
}

/// The consumer of an authorization endpoint request, which names its
/// client id and sends no secret.
pub async fn identify(
    ctx: &MessageContext,
    services: &Services,
    config: &OAuthConfig,
) -> StoreResult<Result<Consumer, Refusal>> {
    let location = &config.locations.client_id;
    let Some(id) = params::front_parameter(ctx, location, "client_id") else {
        return Ok(Err(match location {
            Some(variable) => refuse(faults::FAILED_TO_RESOLVE_CLIENT_ID, variable),
            None => faults::missing("client_id"),
        }));
    };
    Ok(match Consumer::find(services, &id).await? {
        Ok(consumer) => Ok(consumer),
        Err(_) => {
            let cause = format!("Invalid client id : {id}. ClientId is Invalid");
            Err(refuse(faults::INVALID_REQUEST_CLIENT, cause))
        }
    })
}
