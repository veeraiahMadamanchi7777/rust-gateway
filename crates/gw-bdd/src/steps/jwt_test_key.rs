//! A JSON Web Token signed with the test RSA key (`kid` `key-1` of the
//! key set in `crates/gw-policies/tests/fixtures/jwt/`), and a backend
//! that answers with that key set: for a JWT checked against an issuer's
//! JWKS URI, which the gateway fetches from the mock backend like any
//! other real host.

use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::given;
use gw_core::Message;
use gw_kit::{JwtCodec, JwtKey};
use serde_json::{json, Map, Value};

fn fixture(name: &str) -> String {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../gw-policies/tests/fixtures/jwt"
    );
    std::fs::read_to_string(format!("{dir}/{name}")).expect("the JWT test fixture")
}

/// Sets `${jwt}`: RS256, `kid` `key-1`, the claims of the docstring.
#[given("a JWT signed with the test key with the claims:")]
fn signed(world: &mut GatewayWorld, step: &Step) {
    let claims: Map<String, Value> =
        serde_json::from_str(&world.docstring(step)).expect("the claims are a JSON object");
    let header = json!({"alg": "RS256", "typ": "JWT", "kid": "key-1"});
    let header = header.as_object().cloned().expect("an object");
    let key = JwtKey::PrivatePem(fixture("private.pem"));
    let token = JwtCodec::sign(&header, &claims, &key).expect("the token is signed");
    world.vars.insert("jwt".into(), token);
}

/// Every call to a real host, the key set's URI included, gets the
/// test key set.
#[given("the backend responds with the test key set")]
async fn key_set(world: &mut GatewayWorld) {
    let mut reply = world.backend_reply.take().unwrap_or(Message::response(200));
    reply.body = fixture("jwks.json").into_bytes();
    world.gw().await.backend.set_fallback(reply.clone());
    world.backend_reply = Some(reply);
}
