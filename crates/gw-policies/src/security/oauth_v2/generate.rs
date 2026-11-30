//! GenerateAccessToken for the client_credentials and password grants.

use super::client::{authenticate, parameter};
use super::config::OAuthConfig;
use super::faults::{self, refuse, required, Refusal};
use super::issue::{issue, report, Grant};
use crate::security::consumer::Consumer;
use crate::security::entities::{self, ApiProduct};
use gw_core::ports::{EntityKind, StoreResult};
use gw_core::{Fault, MessageContext, Services, Variables};
use gw_kit::store_fault;
use std::collections::BTreeMap;

const SUPPORTED: [&str; 2] = ["client_credentials", "password"];

fn grant_type(ctx: &MessageContext, config: &OAuthConfig) -> Result<String, Refusal> {
    let given = parameter(ctx, &config.locations.grant_type, "grant_type");
    let grant_type = given.ok_or_else(|| required("grant_type"))?;
    let listed = config.supported_grant_types.contains(&grant_type);
    match listed && SUPPORTED.contains(&grant_type.as_str()) {
        true => Ok(grant_type),
        false => Err(refuse(faults::UNSUPPORTED_GRANT_TYPE, grant_type)),
    }
}

/// The custom attributes of a new token, from `<Attributes>`.
pub fn attributes(vars: &dyn Variables, config: &OAuthConfig) -> BTreeMap<String, String> {
    let resolved = config.attributes.iter();
    resolved
        .filter_map(|spec| Some((spec.name.clone(), spec.value.resolve(vars)?)))
        .collect()
}

/// The scopes of the consumer's approved products, used when the request
/// asks for none.
async fn product_scopes(
    services: &Services,
    products: &[entities::ProductRef],
) -> StoreResult<String> {
    let mut scopes: Vec<String> = Vec::new();
    for product in products
        .iter()
        .filter(|p| p.status.eq_ignore_ascii_case("approved"))
    {
        let kind = EntityKind::ApiProduct;
        let loaded = entities::load::<ApiProduct>(services, kind, &product.apiproduct).await?;
        for scope in loaded.map(|p| p.scopes).unwrap_or_default() {
            if !scopes.contains(&scope) {
                scopes.push(scope);
            }
        }
    }
    Ok(scopes.join(" "))
}

/// What to issue for an authenticated request, or why not.
async fn grant(
    ctx: &MessageContext,
    services: &Services,
    config: &OAuthConfig,
    consumer: &Consumer,
    grant_type: String,
) -> StoreResult<Result<Grant, Refusal>> {
    let password_grant = grant_type == "password";
    let user = parameter(ctx, &config.locations.user_name, "username");
    let password = parameter(ctx, &config.locations.password, "password");
    let missing = [
        (user.is_none(), "username"),
        (password.is_none(), "password"),
    ];
    if let Some((_, name)) = missing.iter().find(|(absent, _)| password_grant && *absent) {
        return Ok(Err(required(name)));
    }
    let scope = match parameter(ctx, &config.locations.scope, "scope") {
        Some(scope) => scope,
        None => product_scopes(services, &consumer.credential.api_products).await?,
    };
    let end_user = config
        .locations
        .app_end_user
        .as_ref()
        .and_then(|v| ctx.get(v));
    Ok(Ok(Grant {
        grant_type,
        scope,
        end_user: end_user.map(|v| v.to_string()).or(user).unwrap_or_default(),
        attributes: attributes(ctx, config),
        with_refresh_token: password_grant,
        refresh_count: 0,
    }))
}

pub async fn execute(config: &OAuthConfig, ctx: &mut MessageContext) -> Result<(), Fault> {
    let services = ctx.services()?;
    let unavailable = |e| store_fault(&config.name, e);
    let refused = |ctx: &mut MessageContext, refusal: Refusal| {
        refusal.into_fault(ctx, &config.name, config.generate_response)
    };
    let grant_type = match grant_type(ctx, config) {
        Ok(grant_type) => grant_type,
        Err(refusal) => return Err(refused(ctx, refusal)),
    };
    let consumer = match authenticate(ctx, &services, config).await? {
        Ok(consumer) => consumer,
        Err(refusal) => return Err(refused(ctx, refusal)),
    };
    let grant = grant(ctx, &services, config, &consumer, grant_type).await;
    let grant = match grant.map_err(unavailable)? {
        Ok(grant) => grant,
        Err(refusal) => return Err(refused(ctx, refusal)),
    };
    let client_id = consumer.credential.consumer_key.clone();
    let issued = issue(ctx, &services, config, &client_id, grant)
        .await
        .map_err(unavailable)?;
    report(ctx, config, &consumer, &issued);
    Ok(())
}
