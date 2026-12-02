use crate::common::{fixture_policy, text, var, World};
use crate::oauth_support::{error_body, field, issue, password_grant, token_request};
use crate::seed::{self, KEY};
use gw_core::Value;
use serde_json::json;

async fn world() -> World {
    let world = World::new();
    seed::consumer(&world).await;
    world
}

#[tokio::test]
async fn client_credentials_returns_the_documented_token_response() {
    let world = world().await;
    let token = issue(
        &world,
        "oauth_v2/generate.xml",
        "grant_type=client_credentials",
    )
    .await;
    let expected = [
        ("token_type", "BearerToken"),
        ("client_id", KEY),
        ("status", "approved"),
        ("expires_in", "1799"),
        ("issued_at", "1704067200000"),
        ("organization_name", "acme"),
        ("application_name", "app-1"),
        ("api_product_list", "[weather-basic]"),
        ("developer.email", "ada@example.com"),
        ("scope", "read"),
        ("tenant", "default-tenant"),
    ];
    for (name, value) in expected {
        assert_eq!(field(&token, name), value, "{name}");
    }
    assert!(field(&token, "access_token").len() >= 24);
    assert_eq!(
        token.get("refresh_token"),
        None,
        "client_credentials has no refresh token"
    );
}

#[tokio::test]
async fn the_password_grant_also_returns_a_refresh_token() {
    let world = world().await;
    let token = password_grant(&world).await;
    assert!(field(&token, "refresh_token").len() >= 24);
    assert_eq!(field(&token, "refresh_token_status"), "approved");
    assert_eq!(field(&token, "refresh_token_expires_in"), "86399");
    assert_eq!(field(&token, "refresh_count"), "0");

    let mut ctx = token_request(&world, "grant_type=password&password=pw");
    let f = fixture_policy("oauth_v2/generate.xml")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    let expected = ("InvalidRequest", "steps.oauth.v2.InvalidRequest", 400);
    assert_eq!((f.name.as_str(), f.code.as_str(), f.status), expected);
    let body = json!({"ErrorCode": "invalid_request", "Error": "Required param : username"});
    assert_eq!(error_body(&f), body);
}

#[tokio::test]
async fn without_generate_response_the_token_is_in_flow_variables() {
    let world = world().await;
    let mut ctx = token_request(&world, "grant_type=client_credentials");
    ctx.request.headers.set("x-tenant", "blue");
    fixture_policy("oauth_v2/generate_no_response.xml")
        .execute(&mut ctx)
        .await
        .unwrap();
    assert_eq!(ctx.response().status, 0, "no response is generated");
    let token = |name: &str| text(&ctx, &format!("oauthv2accesstoken.OA-Quiet.{name}"));
    assert!(token("access_token").is_some());
    assert_eq!(token("expires_in").as_deref(), Some("1799"));
    assert_eq!(token("tenant").as_deref(), Some("blue"));
}

#[tokio::test]
async fn an_invalid_client_is_reported_by_response_or_by_fault_variables() {
    let world = world().await;
    let mut ctx = token_request(&world, "grant_type=client_credentials");
    ctx.request
        .headers
        .set("Authorization", "Basic bm9wZTpub3Bl"); // nope:nope
    let f = fixture_policy("oauth_v2/generate.xml")
        .execute(&mut ctx)
        .await
        .unwrap_err();
    let expected = ("invalid_client", "steps.oauth.v2.invalid_client", 401);
    assert_eq!((f.name.as_str(), f.code.as_str(), f.status), expected);
    let body = json!({"ErrorCode": "invalid_client", "Error": "ClientId is Invalid"});
    assert_eq!(error_body(&f), body);

    let quiet = fixture_policy("oauth_v2/generate_no_response.xml");
    let f = quiet.execute(&mut ctx).await.unwrap_err();
    let expected = (
        "InvalidClientIdentifier",
        "steps.oauth.v2.InvalidClientIdentifier",
        500,
    );
    assert_eq!((f.name.as_str(), f.code.as_str(), f.status), expected);
    assert_eq!(f.response, None);
    assert_eq!(var(&ctx, "oauthV2.OA-Quiet.failed"), Value::Bool(true));
    let name = text(&ctx, "oauthV2.OA-Quiet.fault.name");
    assert_eq!(name.as_deref(), Some("InvalidClientIdentifier"));
    let cause = text(&ctx, "oauthV2.OA-Quiet.fault.cause");
    assert_eq!(cause.as_deref(), Some("ClientId is Invalid"));
}

#[tokio::test]
async fn a_wrong_secret_is_an_invalid_client() {
    let world = world().await;
    let form = format!("grant_type=client_credentials&client_id={KEY}&client_secret=wrong");
    let mut ctx = token_request(&world, &form);
    ctx.request.headers.remove("Authorization");
    let generate = fixture_policy("oauth_v2/generate.xml");
    let f = generate.execute(&mut ctx).await.unwrap_err();
    assert_eq!((f.name.as_str(), f.status), ("invalid_client", 401));

    // The same request with the right secret in the form succeeds.
    let good = form.replace("wrong", seed::SECRET);
    let mut ctx = token_request(&world, &good);
    ctx.request.headers.remove("Authorization");
    generate.execute(&mut ctx).await.unwrap();
}

#[tokio::test]
async fn the_grant_type_must_be_present_and_supported() {
    let world = world().await;
    let generate = fixture_policy("oauth_v2/generate.xml");
    let f = generate
        .execute(&mut token_request(&world, ""))
        .await
        .unwrap_err();
    assert_eq!((f.name.as_str(), f.status), ("InvalidRequest", 400));
    assert_eq!(
        error_body(&f)["Error"],
        json!("Required param : grant_type")
    );

    let mut ctx = token_request(&world, "grant_type=implicit");
    let quiet = fixture_policy("oauth_v2/generate_no_response.xml");
    let f = quiet.execute(&mut ctx).await.unwrap_err();
    let expected = (
        "UnSupportedGrantType",
        "steps.oauth.v2.UnSupportedGrantType",
        500,
    );
    assert_eq!((f.name.as_str(), f.code.as_str(), f.status), expected);
}
