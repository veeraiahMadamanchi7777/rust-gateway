//! The native side of `crypto`: hashes and date formatting.

use base64::Engine;
use gw_kit::{JavaDateFormat, TimeZone};
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use std::time::{SystemTime, UNIX_EPOCH};

fn digest(algorithm: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    Ok(match algorithm {
        "MD5" => Md5::digest(data).to_vec(),
        "SHA-1" => Sha1::digest(data).to_vec(),
        "SHA-256" => Sha256::digest(data).to_vec(),
        "SHA-512" => Sha512::digest(data).to_vec(),
        other => return Err(format!("crypto: {other} is not a supported hash")),
    })
}

/// The hash of `data` as lower-case hex (`hex`) or as base64.
pub fn hash(algorithm: &str, data: &str, encoding: &str) -> Result<String, String> {
    let bytes = digest(algorithm, data.as_bytes())?;
    Ok(match encoding {
        "hex" => bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
        _ => base64::engine::general_purpose::STANDARD.encode(bytes),
    })
}

/// `crypto.dateFormat(format, zone, time)`: `time` is milliseconds since
/// the Unix epoch, or empty for `now`.
pub fn date_format(
    format: &str,
    zone: &str,
    time: &str,
    now: SystemTime,
) -> Result<String, String> {
    let pattern = JavaDateFormat::parse(format).map_err(|e| format!("crypto.dateFormat: {e}"))?;
    let unknown = || format!("crypto.dateFormat: the time zone `{zone}` is not supported");
    let zone = TimeZone::parse(zone).ok_or_else(unknown)?;
    let millis = match time {
        "" => now
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64,
        text => {
            let number: f64 = text.parse().map_err(|_| "crypto.dateFormat: bad time")?;
            number as i64
        }
    };
    Ok(pattern.format(millis, &zone))
}
