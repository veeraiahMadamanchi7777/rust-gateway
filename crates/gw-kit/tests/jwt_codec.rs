use gw_kit::{JwtCodec, JwtError, JwtKey};
use serde_json::{json, Map, Value};

fn object(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

// The example token of jwt.io: HS256, secret "your-256-bit-secret".
const EXAMPLE: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.\
    eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyfQ.\
    SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c";

fn example() -> String {
    EXAMPLE.split_whitespace().collect()
}

#[test]
fn decodes_and_verifies_a_known_token() {
    let jwt = JwtCodec::decode(&example()).unwrap();
    assert_eq!(jwt.algorithm(), "HS256");
    assert_eq!(jwt.claims["name"], json!("John Doe"));
    assert_eq!(jwt.key_id(), None);
    let key = JwtKey::Secret(b"your-256-bit-secret".to_vec());
    assert_eq!(JwtCodec::verify(&jwt, &key), Ok(()));
    let wrong = JwtKey::Secret(b"another-secret".to_vec());
    assert_eq!(
        JwtCodec::verify(&jwt, &wrong),
        Err(JwtError::SignatureMismatch)
    );
}

#[test]
fn signing_reproduces_the_known_token() {
    let header = object(json!({"alg": "HS256", "typ": "JWT"}));
    let claims = object(json!({"sub": "1234567890", "name": "John Doe", "iat": 1516239022}));
    let key = JwtKey::Secret(b"your-256-bit-secret".to_vec());
    assert_eq!(JwtCodec::sign(&header, &claims, &key).unwrap(), example());
}

#[test]
fn malformed_tokens_and_unfit_keys_are_reported() {
    assert!(matches!(
        JwtCodec::decode("a.b"),
        Err(JwtError::Malformed(_))
    ));
    assert!(matches!(
        JwtCodec::decode("!!.!!.!!"),
        Err(JwtError::Malformed(_))
    ));
    let header = object(json!({"alg": "none"}));
    let key = JwtKey::Secret(b"k".to_vec());
    let unsupported = JwtCodec::sign(&header, &Map::new(), &key);
    assert!(matches!(
        unsupported,
        Err(JwtError::UnsupportedAlgorithm(_))
    ));
    let rs256 = object(json!({"alg": "RS256"}));
    assert!(matches!(
        JwtCodec::sign(&rs256, &Map::new(), &key),
        Err(JwtError::InvalidKey(_))
    ));
    let jwks = JwtKey::Jwks(r#"{"keys": []}"#.into());
    let jwt = JwtCodec::decode(&example().replace(
        "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9",
        "eyJhbGciOiJSUzI1NiJ9",
    ));
    assert_eq!(
        JwtCodec::verify(&jwt.unwrap(), &jwks),
        Err(JwtError::NoMatchingKey)
    );
}
