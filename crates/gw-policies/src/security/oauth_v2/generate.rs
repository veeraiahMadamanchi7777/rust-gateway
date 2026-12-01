//! GenerateAccessToken for the client_credentials, password and
//! authorization_code grants.

use super::client::authenticate;
use super::config::OAuthConfig;
use super::faults::{required, unsupported_grant, Refusal};
use super::issue::{issue, Grant};
use super::{code_grant, params, report, scopes, Outcome};
use crate::security::consumer::Consumer;
use gw_core::{MessageContext, Services, Variables};
use std::collections::BTreeMap;

/// The grants this operation issues tokens for.
const ISSUED: [&str; 3] = ["client_credentials", "password", "authorization_code"];
/// The grants allowed when `<SupportedGrantTypes>` is absent.
const DEFAULT: [&str; 2] = ["authorization_code", "implicit"];

fn grant_type(ctx: &MessageContext, config: &OAuthConfig) -> Result<String, Refusal> {
    let given = params::parameter(ctx, &config.locations.grant_type, "grant_type");
    let grant_type = given.ok_or_else(|| required("grant_type"))?;
    let listed = match config.supported_grant_types.is_empty() {
        true => DEFAULT.contains(&grant_type.as_str()),
        false => config.supported_grant_types.contains(&grant_type),
    };
    match listed && ISSUED.contains(&grant_type.as_str()) {
        true => Ok(grant_type),
        false => Err(unsupported_grant(config.generate_response, &grant_type)),
    }
}

/// The custom attributes of a new token or code, from `<Attributes>`.
pub fn attributes(vars: &dyn Variables, config: &OAuthConfig) -> BTreeMap<String, String> {
    let resolved = config.attributes.iter();
    resolved
        .filter_map(|spec| Some((spec.name.clone(), spec.value.resolve(vars)?)))
        .collect()
}

/// The app end user id, when `<AppEndUser>` names where it is.
pub fn end_user(ctx: &MessageContext, config: &OAuthConfig) -> String {
    let location = config.locations.app_end_user.as_ref();
    location
        .and_then(|v| params::variable(ctx, v))
        .unwrap_or_default()
}

/// The scopes the request asks for, when `<Scope>` names where they are.
pub fn requested_scope(ctx: &MessageContext, config: &OAuthConfig) -> Option<String> {
    let location = config.locations.scope.as_ref();
    location.and_then(|v| params::variable(ctx, v))
}

/// What the client credentials and password grants issue.
async fn direct_grant(
    ctx: &MessageContext,
    services: &Services,
    config: &OAuthConfig,
    consumer: &Consumer,
    grant_type: String,
) -> Outcome<Grant> {
    let password_grant = grant_type == "password";
    for (location, name) in [
        (&config.locations.user_name, "username"),
        (&config.locations.password, "password"),
    ] {
        if password_grant && params::parameter(ctx, location, name).is_none() {
            return Ok(Err(required(name)));
        }
    }
    let requested = requested_scope(ctx, config);
    Ok(Ok(Grant {
        grant_type,
        scope: scopes::grant(services, consumer, requested.as_deref()).await?,
        end_user: end_user(ctx, config),
        attributes: attributes(ctx, config),
        with_refresh_token: password_grant,
        ..Default::default()
    }))
}

pub async fn run(
    config: &OAuthConfig,
    ctx: &mut MessageContext,
    services: &Services,
) -> Outcome<()> {
    let grant_type = attempt!(grant_type(ctx, config));
    let consumer = attempt!(authenticate(ctx, services, config).await?);
    let grant = match grant_type.as_str() {
        "authorization_code" => code_grant::grant(ctx, services, config, &consumer).await?,
        _ => direct_grant(ctx, services, config, &consumer, grant_type).await?,
    };
    let issued = attempt!(issue(ctx, services, config, &consumer, attempt!(grant)).await?);
    report::report(ctx, config, &consumer, &issued);
    Ok(Ok(()))
}
