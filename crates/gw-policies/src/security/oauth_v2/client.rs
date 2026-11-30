//! Client authentication for the token operations: who is asking, and
//! is its secret right.

use super::config::OAuthConfig;
use super::faults::{self, denied, invalid_client, refuse, Refusal};
use crate::security::consumer::Consumer;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use gw_core::{MessageContext, Services};
use gw_kit::{form_param, store_fault, strip_scheme, CredentialSource};

/// A request parameter: from its configured variable, else the form body.
pub fn parameter(ctx: &MessageContext, location: &Option<String>, name: &str) -> Option<String> {
    match location {
        Some(variable) => CredentialSource::variable(variable).read(ctx),
        None => form_param(&ctx.request, name).filter(|value| !value.is_empty()),
    }
}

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
        let id = CredentialSource::variable(variable).read(ctx);
        let id = id.ok_or_else(|| refuse(faults::FAILED_TO_RESOLVE_CLIENT_ID, variable))?;
        return Ok((id, basic(ctx).map(|(_, s)| s).or_else(secret)));
    }
    if let Some((id, secret)) = basic(ctx) {
        return Ok((id, Some(secret)));
    }
    let id = form_param(&ctx.request, "client_id").filter(|id| !id.is_empty());
    let invalid = || invalid_client(config.generate_response, "ClientId is Invalid");
    Ok((id.ok_or_else(invalid)?, secret()))
}

/// The consumer behind the request's client credentials.
pub async fn authenticate(
    ctx: &MessageContext,
    services: &Services,
    config: &OAuthConfig,
) -> Result<Result<Consumer, Refusal>, gw_core::Fault> {
    let (id, secret) = match presented(ctx, config) {
        Ok(found) => found,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let found = Consumer::find(services, &id).await;
    let consumer = match found.map_err(|e| store_fault(&config.name, e))? {
        Ok(consumer) => consumer,
        Err(spec) if spec.name.contains("ApiKey") => {
            let refusal = invalid_client(config.generate_response, "ClientId is Invalid");
            return Ok(Err(refusal));
        }
        Err(spec) => return Ok(Err(denied(spec))),
    };
    let secret_matches = secret.as_deref() == Some(consumer.credential.consumer_secret.as_str());
    Ok(match secret_matches {
        true => Ok(consumer),
        false => Err(invalid_client(
            config.generate_response,
            "Client credentials are invalid",
        )),
    })
}
