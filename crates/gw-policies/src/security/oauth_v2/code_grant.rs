//! The authorization_code grant of GenerateAccessToken: an authorization
//! code is exchanged, once, for an access token and a refresh token.

use super::config::OAuthConfig;
use super::faults::{self, invalid, refuse, required, Refusal};
use super::generate::{attributes, end_user};
use super::issue::{now_millis, Grant};
use super::{params, Outcome};
use crate::security::consumer::Consumer;
use gw_core::{MessageContext, Services};
use gw_domain::entities::{tokens, AuthorizationCode};

const INVALID_CODE: &str = "Invalid Authorization Code";

fn presented(ctx: &MessageContext, config: &OAuthConfig) -> Result<String, Refusal> {
    let location = &config.locations.code;
    let found = params::parameter(ctx, location, "code");
    found.ok_or_else(|| match location {
        Some(variable) => refuse(faults::FAILED_TO_RESOLVE_AUTHORIZATION_CODE, variable),
        None => required("code"),
    })
}

/// The redirect URI has to be repeated when the authorization request
/// carried one, and has to be the same.
fn check_redirect(
    ctx: &MessageContext,
    config: &OAuthConfig,
    code: &AuthorizationCode,
) -> Result<(), Refusal> {
    let given = params::parameter(ctx, &config.locations.redirect_uri, "redirect_uri");
    match given {
        None if code.redirect_uri_sent => Err(required("redirect_uri")),
        Some(uri) if uri != code.redirect_uri => {
            Err(invalid(format!("Invalid redirect_uri : {uri}")))
        }
        _ => Ok(()),
    }
}

/// What to issue for the request's authorization code. The code is
/// used up, whatever follows.
pub async fn grant(
    ctx: &MessageContext,
    services: &Services,
    config: &OAuthConfig,
    consumer: &Consumer,
) -> Outcome<Grant> {
    let presented = attempt!(presented(ctx, config));
    let stored = tokens::code(services, &presented).await?;
    let mine = |c: &AuthorizationCode| c.client_id == consumer.credential.consumer_key;
    let Some(code) = stored.filter(mine) else {
        return Ok(Err(invalid(INVALID_CODE)));
    };
    tokens::delete_code(services, &code.code).await?;
    if code.expires_at <= now_millis(services) {
        return Ok(Err(invalid(INVALID_CODE)));
    }
    attempt!(check_redirect(ctx, config, &code));
    let mut inherited = code.attributes.clone();
    inherited.extend(attributes(ctx, config));
    let user = Some(end_user(ctx, config)).filter(|u| !u.is_empty());
    Ok(Ok(Grant {
        grant_type: "authorization_code".into(),
        scope: code.scope,
        end_user: user.unwrap_or(code.end_user),
        attributes: inherited,
        with_refresh_token: true,
        ..Default::default()
    }))
}
