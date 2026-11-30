use crate::common::{fault, fixture_policy, named, run, text, World};
use crate::oauth_support::{field, issue, password_grant};
use crate::seed::{self, call, with, KEY};
use gw_core::ports::EntityKind;
use gw_core::MessageContext;
use serde_json::json;
use std::time::Duration;

async fn world() -> World {
    let world = World::new();
    seed::consumer(&world).await;
    world
}

/// An API call carrying a bearer token.
fn bearer(world: &World, token: &str, suffix: &str) -> MessageContext {
    let mut ctx = call(world, "GET", suffix);
    ctx.request
        .headers
        .set("Authorization", &format!("Bearer {token}"));
    ctx
}

async fn rejected(world: &World, token: &str, suffix: &str) -> (String, String, u16) {
    let mut ctx = bearer(world, token, suffix);
    fault(&fixture_policy("oauth_v2/verify.xml"), &mut ctx).await
}

#[tokio::test]
async fn an_issued_token_verifies_and_populates_the_documented_variables() {
    let world = world().await;
    let issued = password_grant(&world).await;
    let token = field(&issued, "access_token");
    world.clock.advance(Duration::from_secs(60));
    let mut ctx = bearer(&world, token, "/forecast/today");
    run(&fixture_policy("oauth_v2/verify.xml"), &mut ctx)
        .await
        .unwrap();
    let expected = [
        ("organization_name", "acme"),
        ("client_id", KEY),
        ("access_token", token),
        ("token_type", "BearerToken"),
        ("grant_type", "password"),
        ("status", "approved"),
        ("scope", "read"),
        ("issued_at", "1704067200000"),
        ("expires_in", "1740"),
        ("accesstoken.tenant", "default-tenant"),
        ("developer.app.name", "weather-app"),
        ("developer.id", "dev-1"),
        ("developer.email", "ada@example.com"),
        ("app.name", "weather-app"),
        ("apiproduct.name", "weather-basic"),
        ("apiproduct.access", "public"),
        ("apiproduct.developer.quota.limit", "2"),
    ];
    for (name, value) in expected {
        assert_eq!(text(&ctx, name).as_deref(), Some(value), "{name}");
    }
}

#[tokio::test]
async fn a_missing_or_unknown_token_is_rejected() {
    let world = world().await;
    let verify = fixture_policy("oauth_v2/verify.xml");
    let f = fault(&verify, &mut call(&world, "GET", "/forecast")).await;
    let expected = (
        "InvalidAccessToken",
        "steps.oauth.v2.InvalidAccessToken",
        401,
    );
    assert_eq!(named(&f), expected);

    let f = verify
        .execute(&mut bearer(&world, "made-up", "/forecast"))
        .await
        .unwrap_err();
    assert_eq!(f.code, "keymanagement.service.invalid_access_token");
    assert_eq!(
        (f.status, f.message.as_str()),
        (401, "Invalid Access Token")
    );
}

#[tokio::test]
async fn expired_and_revoked_tokens_are_rejected() {
    let world = world().await;
    let issued = issue(
        &world,
        "oauth_v2/generate.xml",
        "grant_type=client_credentials",
    )
    .await;
    let token = field(&issued, "access_token");
    let stored = world.record(EntityKind::AccessToken, token).await;
    let revoked = with(stored.clone(), json!({"status": "revoked"}));
    world.put(EntityKind::AccessToken, token, revoked).await;
    let f = rejected(&world, token, "/forecast").await;
    let code = "steps.oauth.v2.access_token_not_approved";
    assert_eq!(named(&f), ("access_token_not_approved", code, 401));

    world.put(EntityKind::AccessToken, token, stored).await;
    world.clock.advance(Duration::from_secs(1801));
    let f = rejected(&world, token, "/forecast").await;
    let code = "steps.oauth.v2.access_token_expired";
    assert_eq!(named(&f), ("access_token_expired", code, 401));
}

#[tokio::test]
async fn the_product_must_allow_the_call_and_the_app_must_be_approved() {
    let world = world().await;
    let issued = issue(
        &world,
        "oauth_v2/generate.xml",
        "grant_type=client_credentials",
    )
    .await;
    let token = field(&issued, "access_token");
    let f = rejected(&world, token, "/alerts").await;
    let code = "steps.oauth.v2.InvalidAPICallAsNoApiProductMatchFound";
    assert_eq!(
        named(&f),
        ("InvalidAPICallAsNoApiProductMatchFound", code, 401)
    );

    world
        .put(
            EntityKind::App,
            "app-1",
            with(seed::app(), json!({"status": "revoked"})),
        )
        .await;
    let f = rejected(&world, token, "/forecast").await;
    assert_eq!(f.2, 401, "{f:?}");
    assert_eq!(f.1, "keymanagement.service.invalid_client-app_not_approved");
}

#[tokio::test]
async fn a_required_scope_must_be_among_the_token_scopes() {
    let world = world().await;
    let issued = password_grant(&world).await; // scope: read
    let mut ctx = bearer(&world, field(&issued, "access_token"), "/forecast");
    let f = fault(&fixture_policy("oauth_v2/verify_scope.xml"), &mut ctx).await;
    assert_eq!(
        named(&f),
        ("InsufficientScope", "steps.oauth.v2.InsufficientScope", 403)
    );

    let form = "grant_type=password&username=ada&password=pw&scope=read%20write";
    let issued = issue(&world, "oauth_v2/generate.xml", form).await;
    let mut ctx = bearer(&world, field(&issued, "access_token"), "/forecast");
    run(&fixture_policy("oauth_v2/verify_scope.xml"), &mut ctx)
        .await
        .unwrap();
}
