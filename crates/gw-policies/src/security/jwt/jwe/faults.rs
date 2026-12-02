//! From a JWE failure to the JWT policies' documented fault. Which
//! "invalid key" fault is raised follows the key element in use.

use super::super::faults::{self, refuse, Refusal};
use super::keys::JweKeyConfig;
use gw_kit::jwe::JweError;

fn invalid_key(keys: &JweKeyConfig) -> gw_kit::FaultSpec {
    match keys {
        JweKeyConfig::Public { .. } => faults::INVALID_PUBLIC_KEY,
        JweKeyConfig::Private { .. } => faults::INVALID_PRIVATE_KEY,
        JweKeyConfig::Password { .. } => faults::INVALID_PASSWORD_KEY,
        JweKeyConfig::Secret { .. } | JweKeyConfig::Direct { .. } => faults::INVALID_SECRET_KEY,
    }
}

pub fn refusal(error: JweError, keys: &JweKeyConfig) -> Refusal {
    match error {
        JweError::Malformed(why) => refuse(faults::FAILED_TO_DECODE, why),
        JweError::UnsupportedAlgorithm(name) => refuse(faults::ALGORITHM_MISMATCH, name),
        JweError::InvalidKey(why) => refuse(invalid_key(keys), why),
        JweError::WrongKeyType(why) => refuse(faults::WRONG_KEY_TYPE, why),
        JweError::InvalidCurve(why) => refuse(faults::INVALID_CURVE, why),
        JweError::SaltLength { expected, found } => refuse(
            faults::INVALID_SALT_LENGTH,
            format!("expected {expected} bytes, the token has {found}"),
        ),
        JweError::IterationCount { expected, found } => refuse(
            faults::INVALID_ITERATION_COUNT,
            format!("expected {expected}, the token has {found}"),
        ),
        JweError::Decryption(why) => refuse(faults::INVALID_TOKEN, why),
        JweError::InvalidJson(why) => refuse(faults::INVALID_JSON_FORMAT, why),
        JweError::Encryption(why) => refuse(faults::ENCRYPTION_FAILED, why),
    }
}
