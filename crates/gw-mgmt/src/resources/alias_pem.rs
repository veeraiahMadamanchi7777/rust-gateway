//! Checks on what is uploaded to an alias: the certificate (and its
//! chain) as PEM or DER, the private key as unencrypted PEM. What passes
//! is stored as PEM text, which is what the runtime reads.

use crate::error::{ApiError, ApiResult};
use base64::Engine;
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::PrivateKeyDer;
use std::time::{SystemTime, UNIX_EPOCH};
use x509_parser::pem::Pem;

/// The validations `ignoreExpiryValidation` and `ignoreNewlineValidation`
/// turn off.
#[derive(Debug, Default, Clone, Copy)]
pub struct Checks {
    pub ignore_expiry: bool,
    pub ignore_newline: bool,
}

const GLUED: &str = "-----END CERTIFICATE----------BEGIN CERTIFICATE-----";
const SPLIT: &str = "-----END CERTIFICATE-----\n-----BEGIN CERTIFICATE-----";

fn now_seconds() -> i64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    since.as_secs() as i64
}

/// A DER certificate as PEM text; PEM is returned as it is.
fn as_pem(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    if text.contains("-----BEGIN") {
        return text.into_owned();
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    let lines: Vec<&str> = encoded
        .as_bytes()
        .chunks(64)
        .map(|c| std::str::from_utf8(c).unwrap_or_default())
        .collect();
    format!(
        "-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----\n",
        lines.join("\n")
    )
}

/// The certificate chain, checked: at least one certificate, every one
/// parses, none expired (unless ignored), a newline between each (unless
/// ignored, when one is put in).
pub fn certificates(bytes: &[u8], checks: Checks) -> ApiResult<String> {
    let mut text = as_pem(bytes);
    if text.contains(GLUED) {
        if !checks.ignore_newline {
            let message = "the certificate chain has no newline between two certificates \
                           (set ignoreNewlineValidation=true to accept it)";
            return Err(ApiError::invalid(message));
        }
        text = text.replace(GLUED, SPLIT);
    }
    let found = Pem::iter_from_buffer(text.as_bytes()).collect::<Result<Vec<_>, _>>();
    let bad = |e: String| ApiError::invalid(format!("the certificate is not valid PEM: {e}"));
    let found = found.map_err(|e| bad(e.to_string()))?;
    let certs: Vec<_> = found.iter().filter(|p| p.label == "CERTIFICATE").collect();
    if certs.is_empty() {
        return Err(ApiError::invalid("the upload holds no certificate"));
    }
    for pem in certs {
        let cert = pem.parse_x509().map_err(|e| bad(e.to_string()))?;
        let expired = cert.validity().not_after.timestamp() < now_seconds();
        if expired && !checks.ignore_expiry {
            let message = format!(
                "the certificate `{}` has expired (set ignoreExpiryValidation=true to accept it)",
                cert.subject()
            );
            return Err(ApiError::invalid(message));
        }
    }
    Ok(text)
}

/// The private key, checked: PEM, not encrypted, readable.
pub fn private_key(bytes: &[u8]) -> ApiResult<String> {
    let text = String::from_utf8_lossy(bytes).into_owned();
    if text.contains("ENCRYPTED") {
        let message = "encrypted private keys (the `password` field) are not supported: \
                       upload the key unencrypted";
        return Err(ApiError::invalid(message));
    }
    match PrivateKeyDer::from_pem_slice(text.as_bytes()) {
        Ok(_) => Ok(text),
        Err(e) => Err(ApiError::invalid(format!(
            "the private key is not valid PEM: {e}"
        ))),
    }
}
