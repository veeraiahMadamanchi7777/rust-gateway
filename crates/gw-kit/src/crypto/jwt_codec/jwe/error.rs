//! Why encrypting or decrypting a JWE failed, in terms the JWT policies
//! turn into their documented faults. Messages never carry key material.

use josekit::JoseError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JweError {
    /// Not five base64url parts with a JSON header.
    Malformed(String),
    UnsupportedAlgorithm(String),
    /// The key cannot be read (not PEM, wrong password, bad encoding).
    InvalidKey(String),
    /// An RSA key for an EC algorithm, or the other way round.
    WrongKeyType(String),
    /// The EC key's curve differs from the token's (`epk`).
    InvalidCurve(String),
    /// `p2s` of a PBES2 token is not `expected` bytes long.
    SaltLength {
        expected: usize,
        found: usize,
    },
    /// `p2c` of a PBES2 token is not `expected`.
    IterationCount {
        expected: usize,
        found: usize,
    },
    /// The token did not decrypt (wrong key, changed ciphertext or tag).
    Decryption(String),
    /// The decrypted payload is not a JSON object.
    InvalidJson(String),
    Encryption(String),
}

/// josekit's message without its source chain, which might quote input.
fn reason(error: &JoseError) -> String {
    match error {
        JoseError::UnsupportedSignatureAlgorithm(_) => "unsupported algorithm".into(),
        JoseError::InvalidKeyFormat(_) => "invalid key".into(),
        JoseError::InvalidJweFormat(_) => "invalid JWE".into(),
        JoseError::InvalidJson(_) => "invalid JSON".into(),
        JoseError::InvalidJwtFormat(_) => "invalid JWT".into(),
        _ => "failed".into(),
    }
}

impl JweError {
    pub(super) fn encryption(error: JoseError) -> JweError {
        match error {
            JoseError::InvalidKeyFormat(_) => JweError::InvalidKey(reason(&error)),
            other => JweError::Encryption(reason(&other)),
        }
    }

    pub(super) fn decryption(error: JoseError) -> JweError {
        match error {
            JoseError::InvalidKeyFormat(_) => JweError::InvalidKey(reason(&error)),
            JoseError::InvalidJson(_) | JoseError::InvalidJwtFormat(_) => {
                JweError::InvalidJson(reason(&error))
            }
            other => JweError::Decryption(reason(&other)),
        }
    }
}
