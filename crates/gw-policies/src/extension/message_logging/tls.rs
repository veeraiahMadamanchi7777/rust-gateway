//! TLS for syslog over TCP. With a `<TrustStore>` the server's certificate
//! is checked against the trust store's certificates; without one, against
//! the bundled web PKI roots, the certificates in the file `SSL_CERT_FILE`
//! names, and those added with [`trust_also`]. With `<ClientAuthEnabled>`
//! the key store's certificate and key are sent (two-way TLS).

use gw_core::ports::TlsOptions;
use std::io::{Error, ErrorKind};
use std::sync::{Arc, RwLock};
use tokio_rustls::rustls::crypto::ring::default_provider;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;

static EXTRA_ROOTS: RwLock<Vec<CertificateDer<'static>>> = RwLock::new(Vec::new());

fn certificates(pem: &[u8]) -> Result<Vec<CertificateDer<'static>>, String> {
    let all: Result<Vec<_>, _> = CertificateDer::pem_slice_iter(pem).collect();
    all.map_err(|e| format!("not a PEM certificate: {e}"))
}

/// Trust the PEM certificates as roots for syslog over TLS, in addition
/// to the web PKI roots (a private certificate authority). Returns how
/// many were added.
pub fn trust_also(pem: &[u8]) -> Result<usize, String> {
    let added = certificates(pem)?;
    let count = added.len();
    EXTRA_ROOTS
        .write()
        .map_err(|e| e.to_string())?
        .extend(added);
    Ok(count)
}

fn roots(options: Option<&TlsOptions>) -> std::io::Result<RootCertStore> {
    let mut roots = RootCertStore::empty();
    if let Some(pem) = options.and_then(|o| o.trust_pem.as_deref()) {
        let trusted = certificates(pem.as_bytes()).map_err(Error::other)?;
        roots.add_parsable_certificates(trusted);
        return Ok(roots);
    }
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let from_file = std::env::var_os("SSL_CERT_FILE")
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|pem| certificates(&pem).ok());
    let extra = EXTRA_ROOTS.read().map(|extra| extra.clone());
    for certificate in from_file.into_iter().chain(extra).flatten() {
        // A certificate that is not a usable root is left out.
        let _ = roots.add(certificate);
    }
    Ok(roots)
}

/// The key store's certificate chain and key, for two-way TLS.
fn client_identity(
    options: Option<&TlsOptions>,
) -> std::io::Result<Option<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>)>> {
    let Some(options) = options else {
        return Ok(None);
    };
    let (Some(cert), Some(key)) = (&options.client_cert_pem, &options.client_key_pem) else {
        return Ok(None);
    };
    let chain = certificates(cert.as_bytes()).map_err(Error::other)?;
    let key = PrivateKeyDer::from_pem_slice(key.as_bytes());
    let key = key.map_err(|e| Error::new(ErrorKind::InvalidInput, e.to_string()))?;
    Ok(Some((chain, key)))
}

/// A connector for the options of the policy's `<SSLInfo>`, if any.
pub fn connector(options: Option<&TlsOptions>) -> std::io::Result<TlsConnector> {
    let builder = ClientConfig::builder_with_provider(Arc::new(default_provider()));
    let builder = builder
        .with_safe_default_protocol_versions()
        .map_err(std::io::Error::other)?;
    let builder = builder.with_root_certificates(roots(options)?);
    let config = match client_identity(options)? {
        Some((chain, key)) => builder
            .with_client_auth_cert(chain, key)
            .map_err(Error::other)?,
        None => builder.with_no_client_auth(),
    };
    Ok(TlsConnector::from(Arc::new(config)))
}
