//! Signed JSON Web Tokens: split and decode, sign, and check a signature.
//! Encrypted ones are in [`jwe`].
//! Claim checks (expiry, issuer, audience) stay with the caller, because
//! they need the gateway's `Clock`, not the system time.

pub mod jwe;
mod key;

pub use key::JwtKey;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use jsonwebtoken::{crypto, Algorithm};
use serde_json::{Map, Value};
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JwtError {
    /// Not three base64url parts holding JSON objects.
    Malformed(String),
    UnsupportedAlgorithm(String),
    /// The key cannot be used with the algorithm, or cannot be parsed.
    InvalidKey(String),
    /// No key in the key set matches the token's `kid`.
    NoMatchingKey,
    SignatureMismatch,
}

/// A token split into its parts. Decoding checks nothing but the format.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedJwt {
    pub header: Map<String, Value>,
    pub claims: Map<String, Value>,
    signing_input: String,
    signature: String,
}

impl DecodedJwt {
    pub fn algorithm(&self) -> &str {
        self.header.get("alg").and_then(Value::as_str).unwrap_or("")
    }

    pub fn key_id(&self) -> Option<&str> {
        self.header.get("kid").and_then(Value::as_str)
    }

    /// A token known only by its header and claims, such as a decrypted
    /// JWE; it has no signature to verify.
    pub fn from_parts(header: Map<String, Value>, claims: Map<String, Value>) -> DecodedJwt {
        DecodedJwt {
            header,
            claims,
            signing_input: String::new(),
            signature: String::new(),
        }
    }
}

pub struct JwtCodec;

impl JwtCodec {
    pub fn decode(token: &str) -> Result<DecodedJwt, JwtError> {
        let parts: Vec<&str> = token.trim().split('.').collect();
        let [header, claims, signature] = parts[..] else {
            return Err(JwtError::Malformed("expected three parts".into()));
        };
        Ok(DecodedJwt {
            header: json_part(header)?,
            claims: json_part(claims)?,
            signing_input: format!("{header}.{claims}"),
            signature: signature.to_string(),
        })
    }

    /// Sign with the algorithm named in the header's `alg`.
    pub fn sign(
        header: &Map<String, Value>,
        claims: &Map<String, Value>,
        key: &JwtKey,
    ) -> Result<String, JwtError> {
        let alg = header.get("alg").and_then(Value::as_str).unwrap_or("");
        let algorithm = algorithm(alg)?;
        let encode = |part: &Map<String, Value>| {
            URL_SAFE_NO_PAD.encode(Value::Object(part.clone()).to_string())
        };
        let input = format!("{}.{}", encode(header), encode(claims));
        let signature = crypto::sign(input.as_bytes(), &key.encoding(algorithm)?, algorithm)
            .map_err(|e| JwtError::InvalidKey(e.to_string()))?;
        Ok(format!("{input}.{signature}"))
    }

    /// Check the token's signature with the algorithm in its header.
    pub fn verify(jwt: &DecodedJwt, key: &JwtKey) -> Result<(), JwtError> {
        let algorithm = algorithm(jwt.algorithm())?;
        let decoding = key.decoding(algorithm, jwt.key_id())?;
        let input = jwt.signing_input.as_bytes();
        match crypto::verify(&jwt.signature, input, &decoding, algorithm) {
            Ok(true) => Ok(()),
            Ok(false) => Err(JwtError::SignatureMismatch),
            Err(e) => Err(JwtError::InvalidKey(e.to_string())),
        }
    }
}

fn algorithm(name: &str) -> Result<Algorithm, JwtError> {
    Algorithm::from_str(name).map_err(|_| JwtError::UnsupportedAlgorithm(name.to_string()))
}

pub(crate) fn json_part(part: &str) -> Result<Map<String, Value>, JwtError> {
    let bytes = URL_SAFE_NO_PAD
        .decode(part.trim_end_matches('='))
        .map_err(|e| JwtError::Malformed(e.to_string()))?;
    match serde_json::from_slice(&bytes) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err(JwtError::Malformed("part is not a JSON object".into())),
        Err(e) => Err(JwtError::Malformed(e.to_string())),
    }
}
