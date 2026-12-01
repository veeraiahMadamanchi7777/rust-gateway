//! Encrypted JSON Web Tokens (JWE compact serialization, RFC 7516), with
//! the key and content encryption algorithms the Apigee JWT policies
//! list. The cryptography is josekit's, on its RustCrypto backends; this
//! module chooses the algorithm, prepares the key and names the failure.
//! Claim checks stay with the caller, as for signed tokens.

mod error;
mod key;
mod key_decrypt;
mod pem_key;

pub use error::JweError;
pub use key::JweKey;
pub use pem_key::{KeyKind, PemKey};

use super::{json_part, DecodedJwt};
use josekit::jwe::JweHeader;
use josekit::jwt::{JwtContext, JwtPayload};
use serde_json::{Map, Value};

/// The key encryption algorithms (`alg`) of Apigee's JWT policies.
pub const KEY_ALGORITHMS: [&str; 15] = [
    "dir",
    "RSA-OAEP-256",
    "A128KW",
    "A192KW",
    "A256KW",
    "A128GCMKW",
    "A192GCMKW",
    "A256GCMKW",
    "PBES2-HS256+A128KW",
    "PBES2-HS384+A192KW",
    "PBES2-HS512+A256KW",
    "ECDH-ES",
    "ECDH-ES+A128KW",
    "ECDH-ES+A192KW",
    "ECDH-ES+A256KW",
];

/// The content encryption algorithms (`enc`).
pub const CONTENT_ALGORITHMS: [&str; 6] = [
    "A128CBC-HS256",
    "A192CBC-HS384",
    "A256CBC-HS512",
    "A128GCM",
    "A192GCM",
    "A256GCM",
];

/// True for a token in the five-part JWE compact form.
pub fn is_encrypted(token: &str) -> bool {
    token.trim().split('.').count() == 5
}

/// The protected header of a JWE, read without decrypting anything.
pub fn header(token: &str) -> Result<Map<String, Value>, JweError> {
    let parts: Vec<&str> = token.trim().split('.').collect();
    let [header, _, _, _, _] = parts[..] else {
        return Err(JweError::Malformed("expected five parts".into()));
    };
    json_part(header).map_err(|e| JweError::Malformed(format!("{e:?}")))
}

/// The key length in bytes a content encryption algorithm needs.
fn content_key_length(content: &str) -> Option<usize> {
    Some(match content {
        "A128GCM" => 16,
        "A192GCM" => 24,
        "A128CBC-HS256" | "A256GCM" => 32,
        "A192CBC-HS384" => 48,
        "A256CBC-HS512" => 64,
        _ => return None,
    })
}

/// A `dir` key is the content encryption key itself: it must be exactly
/// as long as the content algorithm (`enc`) needs.
fn check_direct_key(header: &Map<String, Value>, key: &JweKey) -> Result<(), JweError> {
    let JweKey::Direct(bytes) = key else {
        return Ok(());
    };
    let content = header
        .get("enc")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match content_key_length(content) {
        Some(needed) if needed != bytes.len() => Err(JweError::Encryption(format!(
            "the direct key is {} bytes, {content} needs {needed}",
            bytes.len()
        ))),
        _ => Ok(()),
    }
}

/// Encrypt `claims` under `header` (which names `enc` and may hold more
/// fields; `alg` is set from `key_algorithm`).
pub fn encrypt(
    header: &Map<String, Value>,
    claims: &Map<String, Value>,
    key_algorithm: &str,
    key: &JweKey,
) -> Result<String, JweError> {
    let mut header = header.clone();
    check_direct_key(&header, key)?;
    header.insert("alg".into(), Value::String(key_algorithm.into()));
    let header = JweHeader::from_map(header).map_err(JweError::encryption)?;
    let payload = JwtPayload::from_map(claims.clone()).map_err(JweError::encryption)?;
    let encrypter = key.encrypter(key_algorithm)?;
    let context = JwtContext::new();
    context
        .encode_with_encrypter(&payload, &header, encrypter.as_ref())
        .map_err(JweError::encryption)
}

/// Decrypt a token encrypted with `key_algorithm`. Header fields named in
/// `crit` are accepted here; the caller decides about them beforehand.
pub fn decrypt(token: &str, key_algorithm: &str, key: &JweKey) -> Result<DecodedJwt, JweError> {
    let protected = header(token)?;
    let mut context = JwtContext::new();
    let critical = protected.get("crit").and_then(Value::as_array);
    for name in critical.into_iter().flatten().filter_map(Value::as_str) {
        context.add_acceptable_critical(name);
    }
    key.check_token(&protected)?;
    let decrypter = key.decrypter(key_algorithm)?;
    let (payload, header) = context
        .decode_with_decrypter(token.trim(), decrypter.as_ref())
        .map_err(JweError::decryption)?;
    let header: Map<String, Value> = header.claims_set().clone();
    Ok(DecodedJwt::from_parts(header, payload.claims_set().clone()))
}
