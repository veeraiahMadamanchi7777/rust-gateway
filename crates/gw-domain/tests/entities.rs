//! The consumer records every crate shares, in the shape of Apigee's
//! management API JSON.

use gw_core::ports::EntityKind;
use gw_domain::entities::{self, App, Developer};
use gw_testkit::TestServices;
use serde_json::json;

/// A `DeveloperApp` as Apigee's management API returns it, with fields
/// this gateway does not model.
fn apigee_app() -> serde_json::Value {
    json!({
        "appId": "a1b2", "name": "weather-app", "status": "approved",
        "developerId": "dev-1", "callbackUrl": "", "appFamily": "default",
        "createdAt": "1700000000000", "lastModifiedAt": "1700000000000",
        "attributes": [{"name": "DisplayName", "value": "Weather"}],
        "credentials": [{
            "consumerKey": "key-1", "consumerSecret": "secret-1",
            "status": "approved", "issuedAt": "1700000000000", "expiresAt": "-1",
            "apiProducts": [{"apiproduct": "weather", "status": "approved"}],
            "attributes": [], "scopes": []
        }]
    })
}

#[test]
fn an_apigee_developer_app_decodes_with_its_credentials() {
    let app: App = serde_json::from_value(apigee_app()).unwrap();
    assert_eq!(app.app_id, "a1b2");
    let credential = &app.credentials[0];
    assert_eq!(credential.consumer_key, "key-1");
    assert_eq!(credential.expires_at, -1, "string numbers are read");
    assert_eq!(credential.issued_at, 1_700_000_000_000);
    assert_eq!(credential.api_products[0].apiproduct, "weather");
}

#[test]
fn an_apigee_developer_decodes() {
    let developer: Developer = serde_json::from_value(json!({
        "email": "ada@example.com", "firstName": "Ada", "lastName": "L",
        "userName": "ada", "developerId": "dev-1", "status": "active",
        "apps": ["weather-app"], "organizationName": "acme"
    }))
    .unwrap();
    assert_eq!(developer.apps, vec!["weather-app"]);
}

#[tokio::test]
async fn a_saved_app_can_be_found_by_any_of_its_keys() {
    let test = TestServices::new();
    let store = test.services.entities.as_ref();
    let org = &test.services.organization;
    let app: App = serde_json::from_value(apigee_app()).unwrap();
    entities::save_app(store, org, &app).await.unwrap();

    let (found, credential) = entities::find_key(store, org, "key-1")
        .await
        .unwrap()
        .expect("the key is indexed");
    assert_eq!(found.app_id, "a1b2");
    assert_eq!(credential.consumer_secret, "secret-1");
    assert!(entities::find_key(store, org, "nope")
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn a_key_removed_from_its_app_is_no_longer_found() {
    let test = TestServices::new();
    let store = test.services.entities.as_ref();
    let org = &test.services.organization;
    let mut app: App = serde_json::from_value(apigee_app()).unwrap();
    entities::save_app(store, org, &app).await.unwrap();
    app.credentials.clear();
    entities::save_app(store, org, &app).await.unwrap();

    assert!(entities::find_key(store, org, "key-1")
        .await
        .unwrap()
        .is_none());
    let key = entities::key(org, EntityKind::Credential, "key-1");
    assert!(
        store.get(&key).await.unwrap().is_none(),
        "the index is removed"
    );
}
