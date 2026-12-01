//! A backend that speaks TLS, with a certificate from the scenario's
//! test CA. It listens on `localhost`; `${tls.backend}` is its
//! `localhost:port` and `${tls.backend.port}` its port. From then on the
//! gateway's `https` calls to a real host go to it.

use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then};
use gw_testkit::{TlsBackend, TlsBackendOptions};
use reqwest::Method;
use serde_json::{json, Value};

async fn start(world: &mut GatewayWorld, name: &str, trusted: bool, options: TlsBackendOptions) {
    let identity = world.tls.certificate(name, trusted);
    serve(world, identity, options).await;
}

async fn serve(world: &mut GatewayWorld, identity: gw_testkit::Issued, options: TlsBackendOptions) {
    let backend = TlsBackend::start(&identity, &options).await;
    let port = backend.addr().port().to_string();
    world
        .vars
        .insert("tls.backend".into(), format!("localhost:{port}"));
    world.vars.insert("tls.backend.port".into(), port);
    world.gw().await.route.send_https_to(backend.addr());
    world.tls.backend = Some(backend);
}

#[given("a TLS backend")]
async fn tls_backend(world: &mut GatewayWorld) {
    start(world, "localhost", true, TlsBackendOptions::default()).await;
}

#[given("a TLS backend that requires a client certificate")]
async fn requires_client_certificate(world: &mut GatewayWorld) {
    let options = TlsBackendOptions {
        client_ca_pem: Some(world.tls.ca().pem()),
        ..Default::default()
    };
    start(world, "localhost", true, options).await;
}

#[given(expr = "a TLS backend whose certificate is for {string}")]
async fn certificate_for(world: &mut GatewayWorld, name: String) {
    start(world, &name, true, TlsBackendOptions::default()).await;
}

#[given("a TLS backend whose certificate is from an unknown CA")]
async fn unknown_ca(world: &mut GatewayWorld) {
    start(world, "localhost", false, TlsBackendOptions::default()).await;
}

#[given("a TLS backend whose certificate has expired")]
async fn expired(world: &mut GatewayWorld) {
    let identity = world.tls.expired();
    serve(world, identity, TlsBackendOptions::default()).await;
}

#[given("a TLS backend with a self-signed certificate")]
async fn self_signed(world: &mut GatewayWorld) {
    let identity = gw_testkit::self_signed("localhost", &["localhost"]);
    serve(world, identity, TlsBackendOptions::default()).await;
}

#[given("a TLS backend that accepts TLSv1.2 only")]
async fn tls12_only(world: &mut GatewayWorld) {
    let options = TlsBackendOptions {
        tls12_only: true,
        ..Default::default()
    };
    start(world, "localhost", true, options).await;
}

/// The docstring is the record's `sSLInfo`, as Apigee's API takes it.
#[given(expr = "the target server {string} in {string} points at the TLS backend with sSLInfo:")]
async fn target_server(world: &mut GatewayWorld, name: String, env: String, step: &Step) {
    let ssl: Value = serde_json::from_str(&world.docstring(step)).expect("sSLInfo is JSON");
    let port: u16 = world.vars["tls.backend.port"].parse().expect("a port");
    let gw = world.gw().await;
    gw.ensure_environment(&env).await;
    let body = json!({"name": name, "host": "localhost", "port": port, "isEnabled": true,
        "sSLInfo": ssl});
    let path = format!("/environments/{env}/targetservers");
    let (status, reply) = gw.admin(Method::POST, &path, Some(&body)).await;
    assert!((200..300).contains(&status), "{path}: {status} {reply}");
}

#[then(regex = r"^the TLS backend received (\d+) requests?$")]
fn received(world: &mut GatewayWorld, count: usize) {
    assert_eq!(world.tls.seen().len(), count);
}

#[then(expr = "the TLS backend saw the client certificate {string}")]
fn saw_client_certificate(world: &mut GatewayWorld, name: String) {
    let seen = world.tls.seen();
    let last = seen.last().expect("the TLS backend received no request");
    let der = last
        .client_cert_der
        .as_ref()
        .expect("no client certificate");
    assert_eq!(world.tls.name_of(der), Some(name.as_str()));
}

#[then("the TLS backend saw no client certificate")]
fn saw_no_client_certificate(world: &mut GatewayWorld) {
    let seen = world.tls.seen();
    let last = seen.last().expect("the TLS backend received no request");
    assert!(last.client_cert_der.is_none(), "a client certificate came");
}

#[then(expr = "the TLS backend negotiated the protocol {string}")]
fn negotiated_protocol(world: &mut GatewayWorld, protocol: String) {
    let seen = world.tls.seen();
    let last = seen.last().expect("the TLS backend received no request");
    assert_eq!(last.protocol, protocol);
}

#[then(expr = "the TLS backend negotiated the cipher {string}")]
fn negotiated_cipher(world: &mut GatewayWorld, cipher: String) {
    let seen = world.tls.seen();
    let last = seen.last().expect("the TLS backend received no request");
    assert_eq!(last.cipher, cipher);
}

#[then(expr = "the TLS backend received a request with path {string}")]
fn received_path(world: &mut GatewayWorld, path: String) {
    let seen = world.tls.seen();
    let last = seen.last().expect("the TLS backend received no request");
    assert_eq!(last.request.path, path);
}
