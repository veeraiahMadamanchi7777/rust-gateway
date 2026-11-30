use crate::common::{fault, fixture_policy, named, run, text, var, World};
use crate::seed::{self, call, with};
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
async fn the_product_must_cover_the_proxy_environment_and_path() {
    let expected = (
        "InvalidApiKeyForGivenResource",
        "oauth.v2.InvalidApiKeyForGivenResource",
        401,
    );
    let w = world().await;
    assert_eq!(named(&rejected(&w, "GET", "/alerts").await), expected);
    let changes = [
        json!({"proxies": ["payments"]}),
        json!({"environments": ["prod"]}),
        json!({"apiResources": ["/forecast"]}),
    ];
    for change in changes {
        let w = world().await;
        w.put(
            EntityKind::ApiProduct,
            "weather-basic",
            with(seed::product(), change.clone()),
        )
        .await;
        let f = rejected(&w, "GET", "/forecast/today").await;
        assert_eq!(named(&f), expected, "{change}");
    }
}

#[tokio::test]
async fn operations_match_on_proxy_resource_and_method() {
    let w = world().await;
    let operations = json!({"proxies": [], "apiResources": [], "operationGroup": {
        "operationConfigs": [{
            "apiSource": "weather",
            "operations": [{"resource": "/forecast/*", "methods": ["GET"]}],
            "quota": {"limit": "7", "interval": "1", "timeUnit": "hour"}
        }]
    }});
    w.put(
        EntityKind::ApiProduct,
        "weather-basic",
        with(seed::product(), operations),
    )
    .await;
    let policy = fixture_policy("verify_api_key/query.xml");
    let mut ctx = call(&w, "GET", "/forecast/today");
    run(&policy, &mut ctx).await.unwrap();
    let limit = text(&ctx, "verifyapikey.VK-1.apiproduct.operation.quota.limit");
    assert_eq!(limit.as_deref(), Some("7"));

    let expected = (
        "InvalidApiKeyForGivenResource",
        "oauth.v2.InvalidApiKeyForGivenResource",
        401,
    );
    assert_eq!(
        named(&rejected(&w, "POST", "/forecast/today").await),
        expected
    );
    assert_eq!(
        named(&rejected(&w, "GET", "/forecast/today/hourly").await),
        expected
    );
}

#[tokio::test]
async fn quota_takes_its_limit_from_the_verified_product() {
    let w = world().await;
    let verify = fixture_policy("verify_api_key/query.xml");
    let quota = fixture_policy("verify_api_key/quota_from_product.xml");
    for expect_ok in [true, true, false] {
        let mut ctx = call(&w, "GET", "/forecast");
        run(&verify, &mut ctx).await.unwrap();
        assert_eq!(quota.execute(&mut ctx).await.is_ok(), expect_ok);
        assert_eq!(var(&ctx, "ratelimit.Q-1.allowed.count"), Value::Int(2));
    }
}
