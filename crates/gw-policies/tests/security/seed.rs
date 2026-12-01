//! Consumer records for the tests, in the shape documented in
//! `gw_domain::entities` (Apigee's management API JSON).

use crate::common::World;
use gw_core::ports::EntityKind;
use gw_core::{Message, MessageContext};
use serde_json::{json, Value};

pub const KEY: &str = "key-abc";
pub const SECRET: &str = "secret-xyz";

pub fn developer() -> Value {
    json!({
        "developerId": "dev-1", "email": "ada@example.com", "firstName": "Ada",
        "lastName": "Lovelace", "userName": "ada", "status": "active",
        "attributes": [{"name": "tier", "value": "gold"}]
    })
}

/// The app, with [`credential`] nested in its `credentials`.
pub fn app() -> Value {
    json!({
        "appId": "app-1", "name": "weather-app", "status": "approved",
        "developerId": "dev-1", "callbackUrl": "https://example.com/cb",
        "attributes": [{"name": "channel", "value": "mobile"}],
        "credentials": [credential()]
    })
}

pub fn credential() -> Value {
    json!({
        "consumerKey": KEY, "consumerSecret": SECRET, "status": "approved",
        "expiresAt": -1,
        "apiProducts": [{"apiproduct": "weather-basic", "status": "approved"}]
    })
}

/// A product that allows GET and POST on the `weather` proxy's
/// `/forecast` paths in `test`, with 2 requests per minute.
pub fn product() -> Value {
    json!({
        "name": "weather-basic", "displayName": "Weather Basic",
        "environments": ["test"], "proxies": ["weather"],
        "apiResources": ["/forecast/**"],
        "attributes": [{"name": "access", "value": "public"}],
        "scopes": ["read"],
        "quota": "2", "quotaInterval": "1", "quotaTimeUnit": "minute"
    })
}

pub async fn consumer(world: &World) {
    world.put(EntityKind::Developer, "dev-1", developer()).await;
    world.put(EntityKind::App, "app-1", app()).await;
    let index = json!({"consumerKey": KEY, "appId": "app-1"});
    world.put(EntityKind::Credential, KEY, index).await;
    world
        .put(EntityKind::ApiProduct, "weather-basic", product())
        .await;
}

/// A request to the `weather` proxy at `/v1/weather` + `suffix`.
pub fn call(world: &World, verb: &str, suffix: &str) -> MessageContext {
    let mut request = Message::request(verb, &format!("/v1/weather{suffix}"));
    request.query.push(("apikey".into(), KEY.into()));
    let mut ctx = world.ctx(request);
    ctx.set("proxy.pathsuffix", suffix);
    ctx
}

/// Replace fields of a JSON object.
pub fn with(mut record: Value, changes: Value) -> Value {
    for (name, value) in changes.as_object().cloned().unwrap_or_default() {
        record[name] = value;
    }
    record
}

/// Replace the app's key by `credential`.
pub async fn put_credential(world: &World, credential: Value) {
    let app = with(app(), json!({ "credentials": [credential] }));
    world.put(EntityKind::App, "app-1", app).await;
}
