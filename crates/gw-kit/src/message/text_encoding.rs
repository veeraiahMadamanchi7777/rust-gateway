//! The text encodings policies accept for keys and binary values: `hex`
//! (or `base16`), `base64`, `base64url` and `utf8`.

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;

/// Lower case and without dashes, so `Base-16`, `base16` and `BASE16`
/// name the same encoding (and `SHA-256`, `sha256` the same hash).
pub fn normalize_name(text: &str) -> String {
    text.to_ascii_lowercase().replace('-', "")
}

/// Decode text in a (normalized) encoding; unknown names mean UTF-8.
pub fn decode_bytes(encoding: &str, text: &str) -> Option<Vec<u8>> {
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

/// Encode bytes in a (normalized) encoding; unknown names mean base64.
pub fn encode_bytes(encoding: &str, bytes: &[u8]) -> String {
    match encoding {
        "hex" | "base16" => bytes.iter().map(|b| format!("{b:02x}")).collect(),
        "base64url" => URL_SAFE_NO_PAD.encode(bytes),
        _ => STANDARD.encode(bytes),
    }
}
