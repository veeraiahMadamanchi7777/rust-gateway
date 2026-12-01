//! How a named token is kept: as the hex SHA-256 of its value.

use sha2::{Digest, Sha256};

pub fn of(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}
