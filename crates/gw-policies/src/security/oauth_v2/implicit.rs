//! GenerateAccessTokenImplicitGrant: the access token goes straight to
//! the app's redirect URI, in the fragment. No refresh token.

use super::auth_code::{response_type, state};
use super::client::identify;
use super::config::OAuthConfig;
use super::generate::{attributes, end_user, requested_scope};
use super::issue::{issue, Grant};
use super::report::{set_variables, shown_seconds};
use super::{params, redirect, scopes, Outcome};
use gw_core::{MessageContext, Services};

pub async fn run(
    config: &OAuthConfig,
    ctx: &mut MessageContext,
    services: &Services,
) -> Outcome<()> {
    attempt!(response_type(ctx, config, "token"));
    let consumer = attempt!(identify(ctx, services, config).await?);
    let asked = params::front_parameter(ctx, &config.locations.redirect_uri, "redirect_uri");
    let (uri, _) = attempt!(redirect::target(&consumer.app.callback_url, asked));
    let requested = requested_scope(ctx, config);
    let grant = Grant {
        grant_type: "implicit".into(),
        scope: scopes::grant(services, &consumer, requested.as_deref()).await?,
        end_user: end_user(ctx, config),
        attributes: attributes(ctx, config),
        ..Default::default()
    };
    let issued = attempt!(issue(ctx, services, config, &consumer, grant).await?);
    set_variables(ctx, config, &consumer, &issued);
    if config.generate_response {
        let access = &issued.access;
        let expires_in = shown_seconds(access.issued_at, access.expires_at);
        let mut pairs = vec![
            ("expires_in", expires_in.to_string()),
            ("access_token", access.access_token.clone()),
        ];
        pairs.extend(state(ctx, config).map(|s| ("state", s)));
        redirect::send(ctx, &redirect::with_fragment(&uri, &pairs));
    }
    Ok(Ok(()))
}
