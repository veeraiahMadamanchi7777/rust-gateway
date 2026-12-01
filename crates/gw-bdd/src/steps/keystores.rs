//! Keystores, truststores and references of an environment, written as
//! the records the runtime reads (`gw_domain::entities::Keystore` and
//! `Reference`). They go straight to the record store: these steps do
//! not depend on the management API for keystores.

use crate::harness::ORG;
use crate::GatewayWorld;
use cucumber::given;
use gw_core::ports::{EntityKey, EntityKind, Expected, Scope};
use serde_json::{json, Value};

async fn put(world: &mut GatewayWorld, env: &str, kind: EntityKind, name: &str, body: Value) {
    let gw = world.gw().await;
    gw.ensure_environment(env).await;
    let key = EntityKey::new(ORG, Scope::Environment(env.to_string()), kind, name);
    let written = gw.instance.entities.put(&key, body, Expected::Any).await;
    written.expect("the record is written");
    gw.instance.progress.settle().await;
}

async fn truststore(world: &mut GatewayWorld, name: &str, env: &str, pem: String) {
    let body = json!({"name": name, "aliases": [{"alias": "ca", "certPem": pem}]});
    put(world, env, EntityKind::Keystore, name, body).await;
}

#[given(expr = "the truststore {string} in {string} holds the test CA")]
async fn trusts_test_ca(world: &mut GatewayWorld, name: String, env: String) {
    let pem = world.tls.ca().pem();
    truststore(world, &name, &env, pem).await;
}

#[given(expr = "the truststore {string} in {string} holds another CA")]
async fn trusts_another_ca(world: &mut GatewayWorld, name: String, env: String) {
    let pem = world.tls.other_ca().pem();
    truststore(world, &name, &env, pem).await;
}

async fn keystore(world: &mut GatewayWorld, names: [&str; 4], trusted: bool) {
    let [name, env, common_name, alias] = names;
    let issued = world.tls.certificate(common_name, trusted);
    let entry = json!({"alias": alias, "certPem": issued.cert_pem, "keyPem": issued.key_pem});
    let body = json!({"name": name, "aliases": [entry]});
    put(world, env, EntityKind::Keystore, name, body).await;
}

/// The certificate is issued by the test CA for the common name given.
#[given(
    expr = "the keystore {string} in {string} holds the certificate {string} under the alias {string}"
)]
async fn holds_certificate(
    world: &mut GatewayWorld,
    name: String,
    env: String,
    common_name: String,
    alias: String,
) {
    keystore(world, [&name, &env, &common_name, &alias], true).await;
}

/// As above, issued by a CA the TLS backend does not trust.
#[given(
    expr = "the keystore {string} in {string} holds the untrusted certificate {string} under the alias {string}"
)]
async fn holds_untrusted(
    world: &mut GatewayWorld,
    name: String,
    env: String,
    common_name: String,
    alias: String,
) {
    keystore(world, [&name, &env, &common_name, &alias], false).await;
}

#[given(expr = "the reference {string} in {string} refers to the keystore {string}")]
async fn reference(world: &mut GatewayWorld, name: String, env: String, keystore: String) {
    let body = json!({"name": name, "resourceType": "KeyStore", "refers": keystore});
    put(world, &env, EntityKind::Reference, &name, body).await;
}

/// Sets a property in the environment record's `properties.property`
/// list, as Apigee's `Environment` resource holds it.
#[given(expr = "the environment {string} has the property {string} set to {string}")]
async fn environment_property(world: &mut GatewayWorld, env: String, name: String, value: String) {
    let gw = world.gw().await;
    gw.ensure_environment(&env).await;
    let key = EntityKey::new(ORG, Scope::Organization, EntityKind::Environment, &env);
    let found = gw
        .instance
        .entities
        .get(&key)
        .await
        .expect("the store answers");
    let mut body = found
        .map(|r| r.body)
        .unwrap_or_else(|| json!({"name": env}));
    let property = json!({"name": name, "value": value});
    body["properties"] = json!({"property": [property]});
    let written = gw.instance.entities.put(&key, body, Expected::Any).await;
    written.expect("the record is written");
    gw.instance.progress.settle().await;
}
