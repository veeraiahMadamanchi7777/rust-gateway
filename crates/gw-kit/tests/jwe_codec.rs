//! The JWE codec: encrypt then decrypt, the header read without a key,
//! and the failures the JWT policies turn into faults.

use gw_kit::jwe::{self, JweError, JweKey, KeyKind, PemKey};
use serde_json::{json, Map, Value};

fn map(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

fn claims() -> Map<String, Value> {
    map(json!({"sub": "ada", "iss": "urn://test"}))
}

#[test]
fn a_secret_key_round_trip_keeps_the_claims_and_header() {
    let key = JweKey::Secret(vec![7; 16]);
    let header = map(json!({"enc": "A128GCM", "kid": "k1"}));
    let token = jwe::encrypt(&header, &claims(), "A128KW", &key).unwrap();
    assert!(jwe::is_encrypted(&token));
    let read = jwe::header(&token).unwrap();
    assert_eq!(read["alg"], "A128KW");
    assert_eq!(read["kid"], "k1");
    let decoded = jwe::decrypt(&token, "A128KW", &key).unwrap();
    assert_eq!(decoded.claims["sub"], "ada");
    assert_eq!(decoded.header["enc"], "A128GCM");
}

#[test]
fn another_key_does_not_decrypt() {
    let header = map(json!({"enc": "A256GCM"}));
    let token = jwe::encrypt(&header, &claims(), "A256KW", &JweKey::Secret(vec![1; 32])).unwrap();
    let result = jwe::decrypt(&token, "A256KW", &JweKey::Secret(vec![2; 32]));
    assert!(matches!(result, Err(JweError::Decryption(_))));
}

#[test]
fn a_direct_key_must_be_as_long_as_the_content_algorithm_needs() {
    let header = map(json!({"enc": "A256CBC-HS512"}));
    let short = jwe::encrypt(&header, &claims(), "dir", &JweKey::Direct(vec![3; 32]));
    assert!(matches!(short, Err(JweError::Encryption(_))));
    let fitting = JweKey::Direct(vec![3; 64]);
    let token = jwe::encrypt(&header, &claims(), "dir", &fitting).unwrap();
    assert_eq!(
        jwe::decrypt(&token, "dir", &fitting).unwrap().claims["sub"],
        "ada"
    );
}

#[test]
fn a_password_key_checks_salt_length_and_iteration_count() {
    let key = |salt_length, iterations| JweKey::Password {
        password: b"correct horse".to_vec(),
        salt_length,
        iterations,
    };
    let header = map(json!({"enc": "A128GCM"}));
    let token = jwe::encrypt(&header, &claims(), "PBES2-HS256+A128KW", &key(16, 1000)).unwrap();
    let salt = jwe::decrypt(&token, "PBES2-HS256+A128KW", &key(8, 1000));
    assert!(matches!(
        salt,
        Err(JweError::SaltLength {
            expected: 8,
            found: 16
        })
    ));
    let count = jwe::decrypt(&token, "PBES2-HS256+A128KW", &key(16, 2000));
    assert!(matches!(count, Err(JweError::IterationCount { .. })));
    assert!(jwe::decrypt(&token, "PBES2-HS256+A128KW", &key(16, 1000)).is_ok());
}

#[test]
fn text_that_is_not_pem_is_not_a_key_and_a_five_part_check_reads_the_form() {
    assert!(matches!(
        PemKey::public("hello"),
        Err(JweError::InvalidKey(_))
    ));
    assert!(matches!(
        PemKey::private("hello", None),
        Err(JweError::InvalidKey(_))
    ));
    assert!(!jwe::is_encrypted("a.b.c"));
    assert!(matches!(jwe::header("a.b.c"), Err(JweError::Malformed(_))));
    assert_ne!(KeyKind::Rsa, KeyKind::Ec(None));
}
