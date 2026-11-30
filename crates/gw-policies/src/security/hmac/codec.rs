//! The keyed hashes the HMAC policy offers.

use hmac::digest::core_api::BlockSizeUser;
use hmac::digest::Digest;
use hmac::{Mac, SimpleHmac};

fn mac<D: Digest + BlockSizeUser>(key: &[u8], message: &[u8]) -> Option<Vec<u8>> {
    let mut mac = SimpleHmac::<D>::new_from_slice(key).ok()?;
    mac.update(message);
    Some(mac.finalize().into_bytes().to_vec())
}

/// The HMAC of a message; `None` for an unknown algorithm name. Names
/// are normalized: `sha256`, not `SHA-256`.
pub fn compute(algorithm: &str, key: &[u8], message: &[u8]) -> Option<Vec<u8>> {
    match algorithm {
        "sha1" => mac::<sha1::Sha1>(key, message),
        "sha224" => mac::<sha2::Sha224>(key, message),
        "sha256" => mac::<sha2::Sha256>(key, message),
        "sha384" => mac::<sha2::Sha384>(key, message),
        "sha512" => mac::<sha2::Sha512>(key, message),
        "md5" => mac::<md5::Md5>(key, message),
        _ => None,
    }
}
