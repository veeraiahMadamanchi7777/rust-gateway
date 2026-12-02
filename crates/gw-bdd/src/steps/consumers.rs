//! API products, developers, apps and keys, created through the
//! management API in Apigee's JSON shapes. An app's key is kept as
//! `${key}` and `${<app>.key}`, its secret as `${secret}` and
//! `${<app>.secret}`, and `key:secret` in Base64 (for an
//! `Authorization: Basic` header) as `${basic}` and `${<app>.basic}`.

use crate::GatewayWorld;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use cucumber::given;
use reqwest::Method;
use serde_json::{json, Value};

/// A management call that must succeed.
pub async fn create(world: &mut GatewayWorld, method: Method, path: &str, body: Value) -> Value {
    let (status, reply) = world.gw().await.admin(method, path, Some(&body)).await;
    assert!((200..300).contains(&status), "{path}: {status} {reply}");
    reply
}

fn product(name: &str, proxy: &str) -> Value {
    json!({"name": name, "displayName": name, "approvalType": "auto",
        "environments": ["test"], "proxies": [proxy], "apiResources": ["/", "/**"]})
}

#[given(expr = "an API product {string} for the proxy {string}")]
async fn a_product(world: &mut GatewayWorld, name: String, proxy: String) {
    create(world, Method::POST, "/apiproducts", product(&name, &proxy)).await;
}

#[given(
    expr = "an API product {string} for the proxy {string} with a quota of {int} per {int} {word}"
)]
async fn a_product_with_quota(
    world: &mut GatewayWorld,
    name: String,
    proxy: String,
    quota: u32,
    interval: u32,
    unit: String,
) {
    let mut body = product(&name, &proxy);
    body["quota"] = json!(quota.to_string());
    body["quotaInterval"] = json!(interval.to_string());
    body["quotaTimeUnit"] = json!(unit.trim_end_matches('s'));
    create(world, Method::POST, "/apiproducts", body).await;
}

/// An API product in Apigee's JSON shape, given in full.
#[given(expr = "an API product:")]
async fn a_product_given(world: &mut GatewayWorld, step: &cucumber::gherkin::Step) {
    let text = step.docstring.as_deref().expect("a product body");
    let body: Value = serde_json::from_str(text).expect("a JSON product");
    create(world, Method::POST, "/apiproducts", body).await;
}

#[given(expr = "a developer {string}")]
async fn a_developer(world: &mut GatewayWorld, email: String) {
    let user = email.split('@').next().unwrap_or("dev");
    let body =
        json!({"email": email, "firstName": user, "lastName": "Developer", "userName": user});
    create(world, Method::POST, "/developers", body).await;
}

#[given(expr = "an app {string} of developer {string} with the API product {string}")]
async fn an_app(world: &mut GatewayWorld, app: String, email: String, product: String) {
    let body = json!({"name": app, "apiProducts": [product]});
    let path = format!("/developers/{email}/apps");
    let created = create(world, Method::POST, &path, body).await;
    let credential = &created["credentials"][0];
    let text = |field: &str| credential[field].as_str().expect("an app credential");
    let (key, secret) = (text("consumerKey"), text("consumerSecret"));
    let basic = STANDARD.encode(format!("{key}:{secret}"));
    for (name, value) in [("key", key), ("secret", secret), ("basic", &basic)] {
        world.vars.insert(name.into(), value.into());
        world.vars.insert(format!("{app}.{name}"), value.into());
    }
}

#[given(regex = r#"^the key of app "([^"]+)" of developer "([^"]+)" is (revoked|approved)$"#)]
async fn key_status(world: &mut GatewayWorld, app: String, email: String, status: String) {
    let action = if status == "revoked" {
        "revoke"
    } else {
        "approve"
    };
    let key = world.vars[&format!("{app}.key")].clone();
    let path = format!("/developers/{email}/apps/{app}/keys/{key}?action={action}");
    let (code, reply) = world.gw().await.admin(Method::POST, &path, None).await;
    assert!((200..300).contains(&code), "{path}: {code} {reply}");
}
