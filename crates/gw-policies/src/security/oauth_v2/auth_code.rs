//! GenerateAuthorizationCode: the authorization endpoint of the
//! authorization code grant. The code goes to the app's redirect URI.

use super::client::identify;
use super::config::OAuthConfig;
use super::faults::{invalid, missing, Refusal};
use super::generate::{attributes, end_user, requested_scope};
use super::issue::{new_token, now_millis};
use super::{params, redirect, scopes, Outcome};
use gw_core::{MessageContext, Services};
use gw_domain::entities::{tokens, AuthorizationCode};

/// The request's `response_type`, which has to be `expected`.
pub fn response_type(
    ctx: &MessageContext,
    config: &OAuthConfig,
    expected: &str,
) -> Result<(), Refusal> {
    let location = &config.locations.response_type;
    match params::front_parameter(ctx, location, "response_type") {
        None => Err(missing("response_type")),
        Some(found) if found != expected => {
            Err(invalid(format!("Response type must be {expected}")))
        }
        Some(_) => Ok(()),
    }
}

/// The `state` to send back, when `<State>` names where it is.
pub fn state(ctx: &MessageContext, config: &OAuthConfig) -> Option<String> {
    let location = config.locations.state.as_ref();
    location.and_then(|v| params::variable(ctx, v))
}

fn set_variables(ctx: &mut MessageContext, policy: &str, code: &AuthorizationCode) {
    let prefix = format!("oauthv2authcode.{policy}");
    let values = [
        ("code", &code.code),
        ("redirect_uri", &code.redirect_uri),
        ("scope", &code.scope),
        ("client_id", &code.client_id),
    ];
    for (name, value) in values {
        ctx.set(&format!("{prefix}.{name}"), value.as_str());
    }
    for (name, value) in &code.attributes {
        ctx.set(&format!("{prefix}.{name}"), value.as_str());
    }
}

pub async fn run(
    config: &OAuthConfig,
    ctx: &mut MessageContext,
    services: &Services,
) -> Outcome<()> {
    attempt!(response_type(ctx, config, "code"));
    let consumer = attempt!(identify(ctx, services, config).await?);
    let asked = params::front_parameter(ctx, &config.locations.redirect_uri, "redirect_uri");
    let (uri, sent) = attempt!(redirect::target(&consumer.app.callback_url, asked));
    let requested = requested_scope(ctx, config);
    let imported = config.locations.external_authorization_code.as_ref();
    let imported = imported.and_then(|v| params::variable(ctx, v));
    let now = now_millis(services);
    let code = AuthorizationCode {
        code: imported.unwrap_or_else(new_token),
        client_id: consumer.credential.consumer_key.clone(),
        app_id: consumer.app.app_id.clone(),
        redirect_uri: uri,
        redirect_uri_sent: sent,
        scope: scopes::grant(services, &consumer, requested.as_deref()).await?,
        end_user: end_user(ctx, config),
        issued_at: now,
        expires_at: now + config.lifetime(ctx),
        attributes: attributes(ctx, config),
    };
    tokens::save_code(services, &code).await?;
    set_variables(ctx, &config.name, &code);
    if config.generate_response {
        let mut pairs = vec![("code", code.code.clone())];
        pairs.extend(state(ctx, config).map(|s| ("state", s)));
        redirect::send(ctx, &redirect::with_query(&code.redirect_uri, &pairs));
    }
    Ok(Ok(()))
}
