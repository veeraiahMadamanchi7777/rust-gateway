use super::JwtError;
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey};

/// Key material as it appears in policy configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JwtKey {
    /// A shared secret for the HS* algorithms.
    Secret(Vec<u8>),
    /// A PEM public key, for verifying RS*, PS* and ES* signatures.
    PublicPem(String),
    /// A PEM private key (unencrypted), for signing RS*, PS* and ES*.
    PrivatePem(String),
    /// A JSON Web Key Set; the key is chosen by the token's `kid`.
    Jwks(String),
}

enum Family {
    Hmac,
    Rsa,
    Ec,
}

fn family(algorithm: Algorithm) -> Result<Family, JwtError> {
    use Algorithm::*;
    match algorithm {
        HS256 | HS384 | HS512 => Ok(Family::Hmac),
        RS256 | RS384 | RS512 | PS256 | PS384 | PS512 => Ok(Family::Rsa),
        ES256 | ES384 => Ok(Family::Ec),
        other => Err(JwtError::UnsupportedAlgorithm(format!("{other:?}"))),
    }
}

fn bad_key(e: impl ToString) -> JwtError {
    JwtError::InvalidKey(e.to_string())
}

impl JwtKey {
    pub(super) fn encoding(&self, algorithm: Algorithm) -> Result<EncodingKey, JwtError> {
        match (family(algorithm)?, self) {
            (Family::Hmac, JwtKey::Secret(secret)) => Ok(EncodingKey::from_secret(secret)),
            (Family::Rsa, JwtKey::PrivatePem(pem)) => {
                EncodingKey::from_rsa_pem(pem.as_bytes()).map_err(bad_key)
            }
            (Family::Ec, JwtKey::PrivatePem(pem)) => {
                EncodingKey::from_ec_pem(pem.as_bytes()).map_err(bad_key)
            }
            _ => Err(bad_key("the key does not fit the algorithm")),
        }
    }

    pub(super) fn decoding(
        &self,
        algorithm: Algorithm,
        kid: Option<&str>,
    ) -> Result<DecodingKey, JwtError> {
        match (family(algorithm)?, self) {
            (Family::Hmac, JwtKey::Secret(secret)) => Ok(DecodingKey::from_secret(secret)),
            (Family::Rsa, JwtKey::PublicPem(pem)) => {
                DecodingKey::from_rsa_pem(pem.as_bytes()).map_err(bad_key)
            }
            (Family::Ec, JwtKey::PublicPem(pem)) => {
                DecodingKey::from_ec_pem(pem.as_bytes()).map_err(bad_key)
            }
            (Family::Rsa | Family::Ec, JwtKey::Jwks(json)) => from_jwks(json, kid),
            _ => Err(bad_key("the key does not fit the algorithm")),
        }
    }
}

/// The key with the token's `kid`, or the only key of a one-key set.
fn from_jwks(json: &str, kid: Option<&str>) -> Result<DecodingKey, JwtError> {
    let set: JwkSet = serde_json::from_str(json).map_err(bad_key)?;
    let jwk = match kid {
        Some(kid) => set.find(kid),
        None if set.keys.len() == 1 => set.keys.first(),
        None => None,
    };
    let jwk = jwk.ok_or(JwtError::NoMatchingKey)?;
    DecodingKey::from_jwk(jwk).map_err(bad_key)
}
