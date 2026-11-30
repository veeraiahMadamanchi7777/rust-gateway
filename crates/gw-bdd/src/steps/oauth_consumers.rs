//! Consumers for the OAuth scenarios: API products with scopes, and apps
//! with a callback URL or scopes of their own, created through the
//! management API. An app's id is kept as `${app_id}` and `${<app>.id}`
//! next to its key, secret and Basic credentials.

use super::consumers::create;
use crate::GatewayWorld;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use cucumber::gherkin::Step;
use cucumber::given;
use reqwest::Method;
use serde_json::{json, Value};

fn words(text: &str) -> Vec<&str> {
    text.split([',', ' ']).filter(|w| !w.is_empty()).collect()
}

#[given(expr = "an API product {string} for the proxy {string} with the scopes {string}")]
async fn a_product_with_scopes(
    world: &mut GatewayWorld,
    name: String,
    proxy: String,
    scopes: String,
) {
    let body = json!({"name": name, "displayName": name, "approvalType": "auto",
        "environments": ["test"], "proxies": [proxy], "apiResources": ["/", "/**"],
        "scopes": words(&scopes)});
    create(world, Method::POST, "/apiproducts", body).await;
}

/// Keep what a created app answers with: its id and its first credential.
fn keep_app(world: &mut GatewayWorld, app: &str, created: &Value) {
    let credential = &created["credentials"][0];
    let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
    let (key, secret) = (
        text(&credential["consumerKey"]),
        text(&credential["consumerSecret"]),
    );
    let basic = STANDARD.encode(format!("{key}:{secret}"));
    let id = text(&created["appId"]);
    let values = [
        ("key", key),
        ("secret", secret),
        ("basic", basic),
        ("id", id.clone()),
    ];
    for (name, value) in values {
        world.vars.insert(format!("{app}.{name}"), value.clone());
        if name != "id" {
            world.vars.insert(name.into(), value);
        }
    }
    world.vars.insert("app_id".into(), id);
}

/// An app described by a table of `apiProducts` (comma separated),
/// `callbackUrl` and `scopes` (space separated); every row is optional.
#[given(expr = "an app {string} of developer {string} with:")]
async fn an_app_with(world: &mut GatewayWorld, app: String, email: String, step: &Step) {
    let mut body = json!({"name": app});
    for (field, value) in world.pairs(step) {
        body[field.as_str()] = match field.as_str() {
            "apiProducts" | "scopes" => json!(words(&value)),
            _ => json!(value),
        };
    }
    let path = format!("/developers/{email}/apps");
    let created = create(world, Method::POST, &path, body).await;
    keep_app(world, &app, &created);
}

#[given(expr = "the app id of app {string} of developer {string} is kept as {string}")]
async fn app_id(world: &mut GatewayWorld, app: String, email: String, name: String) {
    let path = format!("/developers/{email}/apps/{app}");
    let (status, reply) = world.gw().await.admin(Method::GET, &path, None).await;
    assert_eq!(status, 200, "{path}: {reply}");
    let id = reply["appId"].as_str().expect("an app id").to_string();
    world.vars.insert(name, id);
}
