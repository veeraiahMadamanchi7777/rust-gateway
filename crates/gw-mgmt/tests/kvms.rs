//! Key value maps and their entries at the three scopes, stored where the
//! KeyValueMapOperations policy reads them.

mod support;

use gw_core::ports::{EntityKey, EntityKind, Scope};
use reqwest::Method;
use serde_json::json;
use support::*;

async fn create_map(api: &Api, prefix: &str) {
    let map = json!({"name": "urls", "encrypted": true});
    let (status, _) = api.call(Method::POST, prefix, Some(map)).await;
    assert_eq!(status, 200, "{prefix}");
    let (_, names) = api.call(Method::GET, prefix, None).await;
    assert_eq!(names, json!(["urls"]));
}

async fn write_entries(api: &Api, entries: &str) {
    let entry = json!({"name": "a", "value": "x,y"});
    let create = |body| api.call(Method::POST, entries, Some(body));
    assert_eq!(create(entry.clone()).await.0, 200);
    assert_eq!(create(entry).await.0, 409);
    let update = json!({"value": "z"});
    api.call(Method::PUT, &format!("{entries}/a"), Some(update))
        .await;
    let (_, listed) = api.call(Method::GET, entries, None).await;
    assert_eq!(
        listed["keyValueEntries"],
        json!([{"name": "a", "value": "z"}])
    );
}

async fn exercise(api: &Api, prefix: &str, scope: Scope) {
    create_map(api, prefix).await;
    let entries = format!("{prefix}/urls/entries");
    write_entries(api, &entries).await;
    let key = EntityKey::new(ORG, scope, EntityKind::KeyValueMap, "urls");
    let stored = api.test.stores.entities.get(&key).await.unwrap().unwrap();
    assert_eq!(
        stored.body["entry"][0]["values"],
        json!(["z"]),
        "the policy's form"
    );
    let entry = format!("{entries}/a");
    assert_eq!(api.call(Method::DELETE, &entry, None).await.0, 200);
    assert_eq!(api.call(Method::GET, &entry, None).await.0, 404);
}

#[tokio::test]
async fn maps_work_at_organization_environment_and_proxy_scope() {
    let api = Api::start().await;
    api.environment("test").await;
    exercise(&api, "/keyvaluemaps", Scope::Organization).await;
    exercise(
        &api,
        "/environments/test/keyvaluemaps",
        Scope::Environment("test".into()),
    )
    .await;
    exercise(
        &api,
        "/apis/weather/keyvaluemaps",
        Scope::Proxy("weather".into()),
    )
    .await;
    assert_eq!(
        api.call(Method::DELETE, "/keyvaluemaps/urls", None).await.0,
        200
    );
    assert_eq!(
        api.call(Method::GET, "/keyvaluemaps/urls/entries", None)
            .await
            .0,
        404
    );
}
