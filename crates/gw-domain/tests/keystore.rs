//! Keystore and reference records: Apigee-style JSON in, PEM out.

use gw_domain::entities::{Keystore, Reference, TlsStores};
use serde_json::json;

fn stores() -> TlsStores {
    let keystore: Keystore = serde_json::from_value(json!({
        "name": "payments-2024",
        "aliases": [
            {"alias": "client", "certPem": "CERT-A\n", "keyPem": "KEY-A"},
            {"alias": "ca", "certPem": "CERT-B"}
        ]
    }))
    .unwrap();
    let reference: Reference = serde_json::from_value(json!({
        "name": "payments", "resourceType": "KeyStore", "refers": "payments-2024"
    }))
    .unwrap();
    let mut stores = TlsStores::default();
    stores.keystores.insert(keystore.name.clone(), keystore);
    stores.references.insert(reference.name.clone(), reference);
    stores
}

#[test]
fn a_keystore_is_found_by_name_or_through_a_reference() {
    let stores = stores();
    assert_eq!(
        stores.resolve("payments-2024").unwrap().name,
        "payments-2024"
    );
    assert_eq!(
        stores.resolve("ref://payments").unwrap().name,
        "payments-2024"
    );
}

#[test]
fn a_missing_reference_or_keystore_is_named() {
    let stores = stores();
    let error = stores.resolve("ref://nope").unwrap_err();
    assert_eq!(error, "reference `nope` does not exist");
    let error = stores.resolve("nope").unwrap_err();
    assert_eq!(error, "keystore `nope` does not exist");
}

#[test]
fn an_alias_holds_its_certificate_and_optional_key() {
    let stores = stores();
    let keystore = stores.resolve("payments-2024").unwrap();
    assert_eq!(
        keystore.alias("client").unwrap().key_pem.as_deref(),
        Some("KEY-A")
    );
    assert_eq!(keystore.alias("ca").unwrap().key_pem, None);
    assert!(keystore.alias("other").is_none());
}

#[test]
fn a_truststore_is_every_certificate_of_the_keystore() {
    let stores = stores();
    let keystore = stores.resolve("payments-2024").unwrap();
    assert_eq!(keystore.trusted_pem(), "CERT-A\nCERT-B");
}

#[test]
fn a_record_is_written_in_the_documented_shape() {
    let keystore = stores().keystores.remove("payments-2024").unwrap();
    let written = serde_json::to_value(&keystore).unwrap();
    assert_eq!(written["aliases"][0]["certPem"], "CERT-A\n");
    assert_eq!(written["aliases"][1].get("keyPem"), None);
}
