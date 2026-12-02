//! HMAC-SHA256, the derived signing key and hex text.

use super::Signer;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

pub fn hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The SHA-256 of `bytes` as lower-case hex: the payload hash.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// `kSigning` = HMAC chain over the date, region, service and
/// `aws4_request`, keyed first with `AWS4` + the secret.
pub fn signing_key(secret: &str, date: &str, signer: &Signer<'_>) -> Vec<u8> {
    let first = hmac(format!("AWS4{secret}").as_bytes(), date.as_bytes());
    let region = hmac(&first, signer.region.as_bytes());
    let service = hmac(&region, signer.service.as_bytes());
    hmac(&service, b"aws4_request")
}
