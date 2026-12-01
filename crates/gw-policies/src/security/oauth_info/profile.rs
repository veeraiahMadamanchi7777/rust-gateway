//! The profile variables GetOAuthV2Info and SetOAuthV2Info set for an
//! access token (and GetOAuthV2Info for a refresh token):
//! `<prefix>.<policy>.*`.

use crate::security::consumer::Consumer;
use gw_core::MessageContext;
use gw_domain::entities::{AccessToken, RefreshToken};

/// A token pair as the profile shows it. Either half may be missing.
pub struct Profile<'a> {
    pub access: Option<&'a AccessToken>,
    pub refresh: Option<&'a RefreshToken>,
    pub consumer: &'a Consumer,
    pub organization: &'a str,
    pub now: i64,
}

fn seconds_left(expires_at: i64, now: i64) -> String {
    ((expires_at - now).max(0) / 1000).to_string()
}

fn consumer_values(profile: &Profile) -> Vec<(&'static str, String)> {
    let Consumer {
        credential,
        app,
        developer,
    } = profile.consumer;
    let products = credential.api_products.iter();
    let products: Vec<&str> = products.map(|p| p.apiproduct.as_str()).collect();
    vec![
        ("developer.id", developer.developer_id.clone()),
        ("developer.app.name", app.name.clone()),
        ("developer.app.id", app.app_id.clone()),
        ("developer.email", developer.email.clone()),
        ("organization_name", profile.organization.to_string()),
        ("api_product_list", format!("[{}]", products.join(", "))),
        ("client_id", credential.consumer_key.clone()),
    ]
}

fn access_values(access: &AccessToken, now: i64) -> Vec<(&'static str, String)> {
    vec![
        ("access_token", access.access_token.clone()),
        ("token_type", access.token_type.clone()),
        ("scope", access.scope.clone()),
        ("expires_in", seconds_left(access.expires_at, now)),
        ("issued_at", access.issued_at.to_string()),
        ("status", access.status.clone()),
        ("refresh_count", access.refresh_count.to_string()),
        ("revoke_reason", access.revoke_reason.clone()),
    ]
}

fn refresh_values(refresh: Option<&RefreshToken>, now: i64) -> Vec<(&'static str, String)> {
    let Some(refresh) = refresh else {
        return vec![("refresh_token_expires_in", "0".to_string())];
    };
    vec![
        ("refresh_token", refresh.refresh_token.clone()),
        ("refresh_token_status", refresh.status.clone()),
        ("refresh_token_issued_at", refresh.issued_at.to_string()),
        (
            "refresh_token_expires_in",
            seconds_left(refresh.expires_at, now),
        ),
    ]
}

/// Set the profile under `<family>.<policy>.`. Custom attributes are set
/// both as `accesstoken.<name>` and directly as `<name>`.
pub fn set(ctx: &mut MessageContext, family: &str, policy: &str, profile: &Profile) {
    let mut values = consumer_values(profile);
    values.extend(refresh_values(profile.refresh, profile.now));
    if let Some(refresh) = profile.refresh.filter(|_| profile.access.is_none()) {
        values.push(("scope", refresh.scope.clone()));
        values.push(("status", refresh.status.clone()));
        values.push(("refresh_count", refresh.refresh_count.to_string()));
        values.push(("revoke_reason", refresh.revoke_reason.clone()));
    }
    values.extend(
        profile
            .access
            .iter()
            .flat_map(|a| access_values(a, profile.now)),
    );
    let prefix = format!("{family}.{policy}");
    for (name, value) in values {
        ctx.set(&format!("{prefix}.{name}"), value);
    }
    let attributes = profile.access.map(|a| &a.attributes);
    let attributes = attributes.or(profile.refresh.map(|r| &r.attributes));
    for (name, value) in attributes.into_iter().flatten() {
        ctx.set(&format!("{prefix}.accesstoken.{name}"), value.as_str());
        ctx.set(&format!("{prefix}.{name}"), value.as_str());
    }
}
