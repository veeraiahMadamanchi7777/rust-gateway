//! `format=pkcs12`: a PKCS #12 file in the `file` field, opened with the
//! `password` field. A file with a private key makes a `KEY_CERT` alias
//! (the key and its certificate chain); one of certificates alone makes a
//! `CERT` alias. Both are kept as PEM, which is what the runtime reads.

use crate::error::{ApiError, ApiResult};
use crate::resources::alias_pem::{self, Checks};
use base64::Engine;
use gw_domain::entities::KeystoreAlias;
use p12_keystore::{KeyStore, KeyStoreEntry, Pkcs12ImportPolicy};

/// PEM text of one DER object.
fn pem(label: &str, der: &[u8]) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(der);
    let lines: Vec<&str> = encoded
        .as_bytes()
        .chunks(64)
        .map(|c| std::str::from_utf8(c).unwrap_or_default())
        .collect();
    format!(
        "-----BEGIN {label}-----\n{}\n-----END {label}-----\n",
        lines.join("\n")
    )
}

/// The key (when there is one) and the certificates, as PEM.
fn contents(store: &KeyStore) -> (Option<String>, String) {
    if let Some((_, chain)) = store.private_key_chain() {
        let certs = chain.certs().iter().map(|c| pem("CERTIFICATE", c.as_der()));
        let key = pem("PRIVATE KEY", chain.key().as_der());
        return (Some(key), certs.collect());
    }
    let certs = store.entries().filter_map(|(_, entry)| match entry {
        KeyStoreEntry::Certificate(cert) => Some(pem("CERTIFICATE", cert.as_der())),
        _ => None,
    });
    (None, certs.collect())
}

/// The alias a PKCS #12 file describes, checked as a `keycertfile`
/// upload is.
pub fn alias(
    name: String,
    file: &[u8],
    password: Option<&[u8]>,
    checks: Checks,
) -> ApiResult<KeystoreAlias> {
    let password = String::from_utf8_lossy(password.unwrap_or_default()).into_owned();
    let store = KeyStore::from_pkcs12(file, &password, Pkcs12ImportPolicy::Relaxed);
    let store = store
        .map_err(|e| ApiError::invalid(format!("the PKCS #12 file could not be read: {e}")))?;
    let (key, certs) = contents(&store);
    let key_pem = match key {
        Some(key) => Some(alias_pem::private_key(key.as_bytes(), None)?),
        None => None,
    };
    Ok(KeystoreAlias {
        alias: name,
        cert_pem: alias_pem::certificates(certs.as_bytes(), checks)?,
        key_pem,
    })
}
