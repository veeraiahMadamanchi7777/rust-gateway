use crate::common::{fixture_policy, World};
use crate::oauth_support::{error_body, field, issue, password_grant, token_request};
use crate::seed::{self, call};
use serde_json::json;
use std::time::Duration;

async fn world() -> World {
    let world = World::new();
    seed::consumer(&world).await;
    world
}

async fn verifies(world: &World, token: &str) -> bool {
    let mut ctx = call(world, "GET", "/forecast");
    ctx.request
        .headers
        .set("Authorization", &format!("Bearer {token}"));
    fixture_policy("oauth_v2/verify.xml")
        .execute(&mut ctx)
        .await
        .is_ok()
}

#[tokio::test]
async fn a_refresh_token_is_exchanged_for_a_new_access_token() {
    let world = world().await;
    let first = password_grant(&world).await;
    let form = format!(
        "grant_type=refresh_token&refresh_token={}",
        field(&first, "refresh_token")
    );
    let second = issue(&world, "oauth_v2/refresh.xml", &form).await;
    assert_ne!(
        field(&second, "access_token"),
        field(&first, "access_token")
    );
    assert_ne!(
        field(&second, "refresh_token"),
        field(&first, "refresh_token")
    );
    assert_eq!(field(&second, "refresh_count"), "1");
    assert_eq!(field(&second, "scope"), "read");
    assert_eq!(
        field(&second, "tenant"),
        "default-tenant",
        "attributes carry over"
    );
    assert!(verifies(&world, field(&second, "access_token")).await);
    assert!(!verifies(&world, field(&first, "access_token")).await);

    // The first refresh token was used up.
    let mut ctx = token_request(&world, &form);
    let f = fixture_policy("oauth_v2/refresh.xml")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    assert_eq!(f.code, "steps.oauth.v2.InvalidRequest");
    assert_eq!(f.status, 400);
    let body = json!({"ErrorCode": "invalid_request", "Error": "Invalid Refresh Token"});
    assert_eq!(error_body(&f), body);
}

#[tokio::test]
async fn an_expired_refresh_token_is_rejected() {
    let world = world().await;
    let first = password_grant(&world).await;
    let form = format!(
        "grant_type=refresh_token&refresh_token={}",
        field(&first, "refresh_token")
    );
    world.clock.advance(Duration::from_secs(86_401));
    let mut ctx = token_request(&world, &form);
    let f = fixture_policy("oauth_v2/refresh.xml")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    assert_eq!(f.code, "steps.oauth.v2.InvalidRequest");
    assert_eq!(f.status, 400);
    let body = json!({"ErrorCode": "InvalidRequest", "Error": "Refresh Token expired"});
    assert_eq!(error_body(&f), body);
}

#[tokio::test]
async fn the_refresh_token_parameter_is_required() {
    let world = world().await;
    let refresh = fixture_policy("oauth_v2/refresh.xml");
    let mut ctx = token_request(&world, "grant_type=refresh_token");
    let f = refresh.execute(&mut ctx).await.unwrap_err();
    assert_eq!((f.name.as_str(), f.status), ("InvalidRequest", 400));

    let config = crate::common::fixture("oauth_v2/refresh.xml").replace(
        "<GenerateResponse",
        "<RefreshToken>request.header.rt</RefreshToken><GenerateResponse",
    );
    let f = crate::common::policy(&config)
        .execute(&mut ctx)
        .await
        .unwrap_err();
    let code = "steps.oauth.v2.FailedToResolveRefreshToken";
    assert_eq!((f.code.as_str(), f.status), (code, 500));
}
