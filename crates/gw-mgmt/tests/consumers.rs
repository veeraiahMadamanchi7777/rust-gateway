//! API products, developers, apps and keys, written in the shared shape
//! the security policies read.

mod support;

use reqwest::Method;
use serde_json::{json, Value};
use support::*;

async fn product(api: &Api, name: &str) {
    let body = json!({"name": name, "environments": ["test"], "proxies": ["weather"], "approvalType": "auto"});
    assert_eq!(
        api.call(Method::POST, "/apiproducts", Some(body)).await.0,
        200
    );
}

async fn developer_with_app(api: &Api) -> Value {
    product(api, "basic").await;
    let developer =
        json!({"email": "Ada@Example.com", "firstName": "Ada", "lastName": "L", "userName": "ada"});
    let (status, created) = api.call(Method::POST, "/developers", Some(developer)).await;
    assert_eq!(status, 200, "{created}");
    let app = json!({"name": "weather-app", "apiProducts": ["basic"], "callbackUrl": "https://cb"});
    let (status, app) = api
        .call(Method::POST, "/developers/ada@example.com/apps", Some(app))
        .await;
    assert_eq!(status, 200, "{app}");
    app
}

fn first_key(app: &Value) -> String {
    app["credentials"][0]["consumerKey"]
        .as_str()
        .unwrap()
        .to_string()
}

#[tokio::test]
async fn products_are_listed_under_api_product() {
    let api = Api::start().await;
    product(&api, "basic").await;
    let (_, listed) = api.call(Method::GET, "/apiproducts", None).await;
    assert_eq!(listed["apiProduct"][0]["name"], "basic");
    assert_eq!(
        api.call(Method::POST, "/apiproducts", Some(json!({"name": "basic"})))
            .await
            .0,
        409
    );
    assert_eq!(
        api.call(Method::DELETE, "/apiproducts/basic", None).await.0,
        200
    );
}

#[tokio::test]
async fn a_new_app_gets_a_key_the_policies_can_find() {
    let api = Api::start().await;
    let app = developer_with_app(&api).await;
    let key = first_key(&app);
    assert_eq!(
        app["credentials"][0]["apiProducts"][0]["status"],
        "approved"
    );

    let store = api.test.stores.entities.as_ref();
    let (found, credential) = gw_domain::entities::find_key(store, ORG, &key)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(found.name, "weather-app");
    assert_eq!(credential.status, "approved");
    let (_, developer) = api
        .call(Method::GET, "/developers/ada@example.com", None)
        .await;
    assert_eq!(developer["apps"], json!(["weather-app"]));
    let (_, apps) = api
        .call(
            Method::GET,
            &format!(
                "/developers/{}/apps?expand=true",
                developer["developerId"].as_str().unwrap()
            ),
            None,
        )
        .await;
    assert_eq!(apps["app"][0]["name"], "weather-app");
}

#[tokio::test]
async fn an_app_with_an_unknown_product_is_refused() {
    let api = Api::start().await;
    api.call(
        Method::POST,
        "/developers",
        Some(json!({"email": "b@example.com"})),
    )
    .await;
    let app = json!({"name": "x", "apiProducts": ["nope"]});
    assert_eq!(
        api.call(Method::POST, "/developers/b@example.com/apps", Some(app))
            .await
            .0,
        400
    );
}

#[tokio::test]
async fn keys_are_revoked_approved_imported_and_deleted() {
    let api = Api::start().await;
    let app = developer_with_app(&api).await;
    let keys = "/developers/ada@example.com/apps/weather-app/keys";
    let key = format!("{keys}/{}", first_key(&app));
    assert_eq!(
        api.call(Method::POST, &format!("{key}?action=revoke"), None)
            .await
            .0,
        200
    );
    assert_eq!(
        api.call(Method::GET, &key, None).await.1["status"],
        "revoked"
    );
    api.call(Method::POST, &format!("{key}?action=approve"), None)
        .await;
    assert_eq!(
        api.call(Method::GET, &key, None).await.1["status"],
        "approved"
    );

    let imported = json!({"consumerKey": "my-key", "consumerSecret": "my-secret"});
    let (status, created) = api.call(Method::POST, keys, Some(imported)).await;
    assert_eq!((status, created["apiProducts"].clone()), (200, json!([])));
    let mine = format!("{keys}/my-key");
    let (_, added) = api
        .call(Method::POST, &mine, Some(json!({"apiProducts": ["basic"]})))
        .await;
    assert_eq!(added["apiProducts"][0]["apiproduct"], "basic");
    let revoke_product = format!("{mine}/apiproducts/basic?action=revoke");
    assert_eq!(api.call(Method::POST, &revoke_product, None).await.0, 200);
    assert_eq!(
        api.call(Method::GET, &mine, None).await.1["apiProducts"][0]["status"],
        "revoked"
    );

    assert_eq!(api.call(Method::DELETE, &mine, None).await.0, 200);
    let store = api.test.stores.entities.as_ref();
    assert!(gw_domain::entities::find_key(store, ORG, "my-key")
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn developers_and_apps_can_be_switched_off() {
    let api = Api::start().await;
    developer_with_app(&api).await;
    let app = "/developers/ada@example.com/apps/weather-app";
    assert_eq!(
        api.call(Method::POST, &format!("{app}?action=revoke"), None)
            .await
            .0,
        204
    );
    assert_eq!(
        api.call(Method::GET, app, None).await.1["status"],
        "revoked"
    );
    let developer = "/developers/ada@example.com";
    assert_eq!(
        api.call(Method::POST, &format!("{developer}?action=inactive"), None)
            .await
            .0,
        204
    );
    assert_eq!(
        api.call(Method::GET, developer, None).await.1["status"],
        "inactive"
    );
    assert_eq!(api.call(Method::DELETE, developer, None).await.0, 200);
    let (_, listed) = api.call(Method::GET, "/developers", None).await;
    assert_eq!(listed["developer"], json!([]));
}
