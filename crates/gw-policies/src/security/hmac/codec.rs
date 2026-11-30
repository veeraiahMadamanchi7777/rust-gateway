//! Hashing and the text encodings of keys and HMAC values.

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use hmac::digest::core_api::BlockSizeUser;
use hmac::digest::Digest;
use hmac::{Mac, SimpleHmac};

/// Lower case and without dashes: `SHA-256` and `sha256` are the same.
pub fn normalized(text: &str) -> String {
    text.to_ascii_lowercase().replace('-', "")
}

fn mac<D: Digest + BlockSizeUser>(key: &[u8], message: &[u8]) -> Option<Vec<u8>> {
    let mut mac = SimpleHmac::<D>::new_from_slice(key).ok()?;
    mac.update(message);
    Some(mac.finalize().into_bytes().to_vec())
}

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

pub fn decode(encoding: &str, text: &str) -> Option<Vec<u8>> {
    match encoding {
        "hex" | "base16" => hex(text),
        "base64" => STANDARD.decode(text).ok(),
        "base64url" => URL_SAFE_NO_PAD.decode(text.trim_end_matches('=')).ok(),
        _ => Some(text.as_bytes().to_vec()),
    }
}

fn hex(text: &str) -> Option<Vec<u8>> {
    let digits = text.as_bytes().chunks(2);
    let byte = |pair: &[u8]| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok();
    text.len()
        .is_multiple_of(2)
        .then(|| digits.map(byte).collect())?
}

pub fn encode(encoding: &str, bytes: &[u8]) -> String {
    match encoding {
        "hex" | "base16" => bytes.iter().map(|b| format!("{b:02x}")).collect(),
        "base64url" => URL_SAFE_NO_PAD.encode(bytes),
        _ => STANDARD.encode(bytes),
    }
}
