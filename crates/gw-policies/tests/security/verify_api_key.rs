use crate::common::{fault, fixture_policy, named, run, text, try_policy, var, World};
use crate::seed::{self, call, with, KEY, SECRET};
use gw_core::ports::EntityKind;
use gw_core::Value;
use serde_json::json;

async fn world() -> World {
    let world = World::new();
    seed::consumer(&world).await;
    world
}

async fn rejected(world: &World, verb: &str, suffix: &str) -> (String, String, u16) {
    let policy = fixture_policy("verify_api_key/query.xml");
    fault(&policy, &mut call(world, verb, suffix)).await
}

#[tokio::test]
async fn a_valid_key_populates_the_documented_variables() {
    let world = world().await;
    let mut ctx = call(&world, "GET", "/forecast/today");
    run(&fixture_policy("verify_api_key/query.xml"), &mut ctx)
        .await
        .unwrap();
    let expected = [
        ("client_id", KEY),
        ("client_secret", SECRET),
        ("developer.app.name", "weather-app"),
        ("developer.app.id", "app-1"),
        ("developer.id", "dev-1"),
        ("developer.email", "ada@example.com"),
        ("developer.tier", "gold"),
        ("app.name", "weather-app"),
        ("app.status", "approved"),
        ("channel", "mobile"),
        ("apiproduct.name", "weather-basic"),
        ("apiproduct.access", "public"),
        ("apiproduct.developer.quota.limit", "2"),
        ("apiproduct.developer.quota.interval", "1"),
        ("apiproduct.developer.quota.timeunit", "minute"),
    ];
    for (name, value) in expected {
        let found = text(&ctx, &format!("verifyapikey.VK-1.{name}"));
        assert_eq!(found.as_deref(), Some(value), "{name}");
    }
    assert_eq!(
        text(&ctx, "apiproduct.name").as_deref(),
        Some("weather-basic")
    );
    assert_eq!(
        text(&ctx, "developer.app.name").as_deref(),
        Some("weather-app")
    );
    assert_eq!(text(&ctx, "client_id").as_deref(), Some(KEY));
}

#[tokio::test]
async fn a_missing_or_unknown_key_is_rejected() {
    let world = world().await;
    let policy = fixture_policy("verify_api_key/query.xml");
    let mut ctx = world.get();
    let f = policy.execute(&mut ctx).await.unwrap_err();
    assert_eq!(
        (f.name.as_str(), f.code.as_str(), f.status),
        (
            "FailedToResolveAPIKey",
            "oauth.v2.FailedToResolveAPIKey",
            401
        )
    );
    assert_eq!(
        f.message,
        "Failed to resolve API Key variable request.queryparam.apikey"
    );
    assert_eq!(var(&ctx, "oauthV2.VK-1.failed"), Value::Bool(true));

    let mut ctx = call(&world, "GET", "/forecast");
    ctx.request.query[0].1 = "nope".into();
    let f = policy.execute(&mut ctx).await.unwrap_err();
    assert_eq!(
        (f.name.as_str(), f.code.as_str(), f.status),
        ("InvalidApiKey", "oauth.v2.InvalidApiKey", 401)
    );
    assert_eq!(f.message, "Invalid ApiKey");
}

#[tokio::test]
async fn revoked_apps_and_inactive_developers_are_rejected() {
    let w = world().await;
    w.put(
        EntityKind::App,
        "app-1",
        with(seed::app(), json!({"status": "revoked"})),
    )
    .await;
    let code = "keymanagement.service.invalid_client-app_not_approved";
    let f = rejected(&w, "GET", "/forecast").await;
    assert_eq!(named(&f), ("invalid_client-app_not_approved", code, 401));

    let w = world().await;
    let inactive = with(seed::developer(), json!({"status": "inactive"}));
    w.put(EntityKind::Developer, "dev-1", inactive).await;
    let code = "keymanagement.service.DeveloperStatusNotActive";
    let f = rejected(&w, "GET", "/forecast").await;
    assert_eq!(named(&f), ("DeveloperStatusNotActive", code, 401));
}

#[tokio::test]
async fn a_key_without_an_approved_product_is_rejected() {
    let w = world().await;
    let none = with(seed::credential(), json!({"apiProducts": []}));
    w.put(EntityKind::Credential, KEY, none).await;
    let code = "keymanagement.service.consumer_key_missing_api_product_association";
    let f = rejected(&w, "GET", "/forecast").await;
    assert_eq!(
        named(&f),
        ("consumer_key_missing_api_product_association", code, 400)
    );
}

#[tokio::test]
async fn revoked_keys_and_revoked_product_associations_are_rejected() {
    let w = world().await;
    let revoked = with(seed::credential(), json!({"status": "revoked"}));
    w.put(EntityKind::Credential, KEY, revoked).await;
    let f = rejected(&w, "GET", "/forecast").await;
    assert_eq!(
        named(&f),
        ("ApiKeyNotApproved", "oauth.v2.ApiKeyNotApproved", 401)
    );

    let w = world().await;
    let products = json!({"apiProducts": [{"apiproduct": "weather-basic", "status": "revoked"}]});
    w.put(
        EntityKind::Credential,
        KEY,
        with(seed::credential(), products),
    )
    .await;
    let f = rejected(&w, "GET", "/forecast").await;
    let expected = (
        "InvalidApiKeyForGivenResource",
        "oauth.v2.InvalidApiKeyForGivenResource",
        401,
    );
    assert_eq!(named(&f), expected);
}

#[test]
fn the_api_key_element_needs_a_reference() {
    let err = try_policy(r#"<VerifyAPIKey name="VK-1"><APIKey/></VerifyAPIKey>"#);
    let message = err.err().expect("must be rejected").to_string();
    assert!(message.contains("SpecifyValueOrRefApiKey"), "{message}");
}
