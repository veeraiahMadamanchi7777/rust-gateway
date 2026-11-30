//! Issuing tokens: creating and storing the records, and reporting them
//! in the token response or in `oauthv2accesstoken.<policy>.*` variables.

use super::config::OAuthConfig;
use crate::security::consumer::Consumer;
use crate::security::entities::{self, AccessToken, RefreshToken, REFRESH_PREFIX};
use gw_core::ports::{EntityKind, StoreResult};
use gw_core::{Message, MessageContext, Services};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::time::UNIX_EPOCH;

/// What a new token is issued for.
pub struct Grant {
    pub grant_type: String,
    pub scope: String,
    pub end_user: String,
    pub attributes: BTreeMap<String, String>,
    pub with_refresh_token: bool,
    pub refresh_count: u32,
}

pub struct Issued {
    pub access: AccessToken,
    pub refresh: Option<RefreshToken>,
}

fn new_token() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

pub fn now_millis(services: &Services) -> i64 {
    let now = services
        .clock
        .now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    now.as_millis() as i64
}

fn new_refresh(grant: &Grant, client_id: &str, now: i64, lifetime: i64) -> RefreshToken {
    RefreshToken {
        refresh_token: new_token(),
        status: "approved".into(),
        client_id: client_id.to_string(),
        issued_at: now,
        expires_at: if lifetime > 0 { now + lifetime } else { 0 },
        scope: grant.scope.clone(),
        end_user: grant.end_user.clone(),
        refresh_count: grant.refresh_count,
        attributes: grant.attributes.clone(),
        ..Default::default()
    }
}

/// Create and store an access token (and a refresh token when granted).
pub async fn issue(
    ctx: &MessageContext,
    services: &Services,
    config: &OAuthConfig,
    client_id: &str,
    grant: Grant,
) -> StoreResult<Issued> {
    let now = now_millis(services);
    let lifetime = config.expires_in.resolve(ctx).unwrap_or(0) as i64;
    let refresh_lifetime = config.refresh_expires_in.resolve(ctx).unwrap_or(0) as i64;
    let refresh = grant
        .with_refresh_token
        .then(|| new_refresh(&grant, client_id, now, refresh_lifetime));
    let access = AccessToken {
        access_token: new_token(),
        token_type: "BearerToken".into(),
        status: "approved".into(),
        client_id: client_id.to_string(),
        issued_at: now,
        expires_at: now + lifetime,
        scope: grant.scope,
        grant_type: grant.grant_type,
        end_user: grant.end_user,
        refresh_token: refresh
            .as_ref()
            .map(|r| r.refresh_token.clone())
            .unwrap_or_default(),
        refresh_count: grant.refresh_count,
        attributes: grant.attributes,
    };
    entities::save(
        services,
        EntityKind::AccessToken,
        &access.access_token,
        &access,
    )
    .await?;
    if let Some(mut refresh) = refresh.clone() {
        refresh.access_token = access.access_token.clone();
        let name = format!("{REFRESH_PREFIX}{}", refresh.refresh_token);
        entities::save(services, EntityKind::AccessToken, &name, &refresh).await?;
    }
    Ok(Issued { access, refresh })
}

fn seconds(from: i64, to: i64) -> String {
    ((to - from).max(0) / 1000).to_string()
}

fn refresh_fields(issued: &Issued) -> Vec<(&'static str, String)> {
    let Some(refresh) = &issued.refresh else {
        return Vec::new();
    };
    vec![
        ("refresh_token", refresh.refresh_token.clone()),
        ("refresh_token_status", refresh.status.clone()),
        ("refresh_token_issued_at", refresh.issued_at.to_string()),
        (
            "refresh_token_expires_in",
            seconds(refresh.issued_at, refresh.expires_at),
        ),
    ]
}

/// The fields of the token response, all strings as Apigee sends them.
fn fields(
    issued: &Issued,
    consumer: &Consumer,
    config: &OAuthConfig,
    org: &str,
) -> Map<String, Value> {
    let access = &issued.access;
    let products: Vec<&str> = consumer
        .credential
        .api_products
        .iter()
        .map(|p| p.apiproduct.as_str())
        .collect();
    let mut out = Map::new();
    let mut put = |name: &str, value: String| out.insert(name.to_string(), json!(value));
    put("access_token", access.access_token.clone());
    put("token_type", access.token_type.clone());
    put("expires_in", seconds(access.issued_at, access.expires_at));
    put("issued_at", access.issued_at.to_string());
    put("status", access.status.clone());
    put("scope", access.scope.clone());
    put("client_id", access.client_id.clone());
    put("application_name", consumer.app.app_id.clone());
    put("api_product_list", format!("[{}]", products.join(", ")));
    put("developer.email", consumer.developer.email.clone());
    put("organization_name", org.to_string());
    put("refresh_count", access.refresh_count.to_string());
    for (name, value) in refresh_fields(issued) {
        put(name, value);
    }
    // Custom attributes are shown unless configured with display="false".
    let hidden = |name: &String| {
        config
            .attributes
            .iter()
            .any(|a| a.name == *name && !a.display)
    };
    for (name, value) in access.attributes.iter().filter(|(name, _)| !hidden(name)) {
        put(name, value.clone());
    }
    out
}

/// Report an issued token: as the response, or as flow variables.
pub fn report(
    ctx: &mut MessageContext,
    config: &OAuthConfig,
    consumer: &Consumer,
    issued: &Issued,
) {
    let org = ctx
        .services()
        .map(|s| s.organization.clone())
        .unwrap_or_default();
    let fields = fields(issued, consumer, config, &org);
    for (name, value) in &fields {
        let variable = format!("oauthv2accesstoken.{}.{name}", config.name);
        ctx.set(&variable, value.as_str().unwrap_or_default());
    }
    if config.generate_response {
        let mut response = Message::response(200);
        response.reason = "OK".into();
        response.headers.set("Content-Type", "application/json");
        response.headers.set("Cache-Control", "no-store");
        response.body = Value::Object(fields).to_string().into_bytes();
        ctx.response = response;
    }
}
