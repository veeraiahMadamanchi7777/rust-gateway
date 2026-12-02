//! PKCS #12 files made from kept certificates and keys, uploaded in the
//! `file` field of a `multipart/form-data` body with a `password` field.

use super::mgmt_forms::{send, Body};
use crate::GatewayWorld;
use cucumber::{given, when};
use p12_keystore::{Certificate, KeyStore, KeyStoreEntry, PrivateKey, PrivateKeyChain};

fn der(pem: &str) -> Vec<u8> {
    let (_, document) = pkcs8::Document::from_pem(pem).expect("PEM");
    document.as_bytes().to_vec()
}

/// A PKCS #12 file of `${<name>.cert}`, and `${<name>.key}` when kept.
fn pkcs12(world: &GatewayWorld, name: &str, password: &str) -> Vec<u8> {
    let cert = world.vars[&format!("{name}.cert")].clone();
    let cert = Certificate::from_der(&der(&cert)).expect("a certificate");
    let entry = match world.vars.get(&format!("{name}.key")) {
        Some(key) => {
            let key = PrivateKey::from_der(&der(key)).expect("a PKCS #8 key");
            KeyStoreEntry::PrivateKeyChain(PrivateKeyChain::new(b"key-1".to_vec(), key, [cert]))
        }
        None => KeyStoreEntry::Certificate(cert),
    };
    let mut store = KeyStore::new();
    store.add_entry(name, entry);
    let writer = store.writer(password).encryption_iterations(1000);
    writer
        .mac_iterations(1000)
        .write()
        .expect("a PKCS #12 file")
}

#[when(
    regex = r#"^I call the management API POST (\S+) with the PKCS #12 file of "([^"]*)" protected by "([^"]*)"$"#
)]
async fn upload(world: &mut GatewayWorld, path: String, name: String, password: String) {
    let file = pkcs12(world, &name, &password);
    let parts = vec![
        ("file".to_string(), file),
        ("password".to_string(), password.into_bytes()),
    ];
    send(world, "POST", &path, Body::Parts(parts)).await;
}

/// A PKCS #12 file written among the Apigee config files, for `apply`.
#[given(
    regex = r#"^the Apigee config file "([^"]*)" is the PKCS #12 file of "([^"]*)" protected by "([^"]*)"$"#
)]
fn config_file(world: &mut GatewayWorld, path: String, name: String, password: String) {
    let file = pkcs12(world, &name, &password);
    let target = super::apply::config_dir(world).join(path);
    std::fs::create_dir_all(target.parent().expect("a parent")).expect("a directory");
    std::fs::write(target, file).expect("the file is written");
}
