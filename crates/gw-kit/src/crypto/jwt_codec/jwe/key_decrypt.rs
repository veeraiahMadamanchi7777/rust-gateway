//! The decrypting half of [`JweKey`]: the josekit decrypter for a key
//! encryption algorithm, and the checks made on the token's header first
//! (PBES2 salt length and iteration count, the ECDH-ES curve).

use super::key::JweKey;
use super::{JweError, KeyKind, PemKey};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use josekit::jwe::{self, JweDecrypter};
use josekit::JoseError;
use serde_json::{Map, Value};

type Decrypter = Box<dyn JweDecrypter>;

fn bad_key(error: JoseError) -> JweError {
    JweError::decryption(error)
}

fn misfit() -> JweError {
    JweError::InvalidKey("the key does not fit the algorithm".into())
}

fn private_decrypter(key: &PemKey, algorithm: &str) -> Result<Decrypter, JweError> {
    let pem = super::key::fitting(key, algorithm)?;
    if algorithm == "RSA-OAEP-256" {
        return Ok(Box::new(
            jwe::RSA_OAEP_256.decrypter_from_pem(pem).map_err(bad_key)?,
        ));
    }
    let alg = super::key::ecdh(algorithm).ok_or_else(misfit)?;
    Ok(Box::new(alg.decrypter_from_pem(pem).map_err(bad_key)?))
}

fn symmetric_decrypter(bytes: &[u8], algorithm: &str) -> Result<Decrypter, JweError> {
    if let Some(alg) = super::key::aes_kw(algorithm) {
        return Ok(Box::new(alg.decrypter_from_bytes(bytes).map_err(bad_key)?));
    }
    let alg = super::key::aes_gcm_kw(algorithm).ok_or_else(misfit)?;
    Ok(Box::new(alg.decrypter_from_bytes(bytes).map_err(bad_key)?))
}

/// `p2s` and `p2c` of a PBES2 header must be what the policy expects.
fn check_password(header: &Map<String, Value>, salt: usize, count: usize) -> Result<(), JweError> {
    let found = header
        .get("p2s")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let found = URL_SAFE_NO_PAD.decode(found).map(|s| s.len()).unwrap_or(0);
    if found != salt {
        return Err(JweError::SaltLength {
            expected: salt,
            found,
        });
    }
    let found = header.get("p2c").and_then(Value::as_u64).unwrap_or(0) as usize;
    if found != count {
        return Err(JweError::IterationCount {
            expected: count,
            found,
        });
    }
    Ok(())
}

/// The curve of the token's ephemeral key must be the private key's.
fn check_curve(header: &Map<String, Value>, curve: &str) -> Result<(), JweError> {
    let epk = header
        .get("epk")
        .and_then(|k| k.get("crv"))
        .and_then(Value::as_str);
    match epk {
        Some(found) if found != curve => Err(JweError::InvalidCurve(format!(
            "the token's key is on {found}, the private key on {curve}"
        ))),
        _ => Ok(()),
    }
}

impl JweKey {
    pub(super) fn decrypter(&self, algorithm: &str) -> Result<Decrypter, JweError> {
        match self {
            JweKey::Private(pem) => private_decrypter(pem, algorithm),
            JweKey::Secret(bytes) => symmetric_decrypter(bytes, algorithm),
            JweKey::Direct(bytes) if algorithm == "dir" => Ok(Box::new(
                jwe::Dir.decrypter_from_bytes(bytes).map_err(bad_key)?,
            )),
            JweKey::Password { password, .. } => {
                let alg = super::key::pbes2(algorithm).ok_or_else(misfit)?;
                Ok(Box::new(
                    alg.decrypter_from_bytes(password).map_err(bad_key)?,
                ))
            }
            _ => Err(misfit()),
        }
    }

    /// What can be checked from the protected header before decrypting.
    pub(super) fn check_token(&self, header: &Map<String, Value>) -> Result<(), JweError> {
        match self {
            JweKey::Password {
                salt_length,
                iterations,
                ..
            } => check_password(header, *salt_length, *iterations),
            JweKey::Private(PemKey {
                kind: KeyKind::Ec(Some(curve)),
                ..
            }) => check_curve(header, curve),
            _ => Ok(()),
        }
    }
}
