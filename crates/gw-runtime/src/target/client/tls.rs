//! The rustls configuration for one backend's `TlsOptions`.

use super::verify::{Checked, NameCheck};
use gw_core::ports::TlsOptions;
use std::sync::Arc;
use tokio_rustls::rustls::client::Resumption;
use tokio_rustls::rustls::crypto::{ring, CryptoProvider};
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::rustls::{version, ClientConfig, RootCertStore, SupportedProtocolVersion};

/// Java writes TLS 1.3 suites as `TLS_AES_...`, rustls as `TLS13_AES_...`.
fn java_name(suite: &tokio_rustls::rustls::SupportedCipherSuite) -> String {
    format!("{:?}", suite.suite()).replace("TLS13_", "TLS_")
}

/// The provider restricted to the listed cipher suites; all when none
/// is listed.
fn provider(ciphers: &[String]) -> Result<CryptoProvider, String> {
    let mut provider = ring::default_provider();
    if ciphers.is_empty() {
        return Ok(provider);
    }
    let listed = |suite: &_| ciphers.iter().any(|c| c.trim() == java_name(suite));
    provider.cipher_suites.retain(listed);
    if provider.cipher_suites.is_empty() {
        return Err(format!("no supported cipher suite in {ciphers:?}"));
    }
    Ok(provider)
}

fn versions(protocols: &[String]) -> Result<Vec<&'static SupportedProtocolVersion>, String> {
    if protocols.is_empty() {
        return Ok(vec![&version::TLS12, &version::TLS13]);
    }
    let known = |name: &String| match name.trim() {
        "TLSv1.2" => Some(&version::TLS12),
        "TLSv1.3" => Some(&version::TLS13),
        _ => None,
    };
    let chosen: Vec<_> = protocols.iter().filter_map(known).collect();
    match chosen.is_empty() {
        true => Err(format!("no supported protocol in {protocols:?}")),
        false => Ok(chosen),
    }
}

fn certs(pem: &str, what: &str) -> Result<Vec<CertificateDer<'static>>, String> {
    let certs: Result<Vec<_>, _> = CertificateDer::pem_slice_iter(pem.as_bytes()).collect();
    let certs = certs.map_err(|e| format!("bad certificate in the {what}: {e}"))?;
    match certs.is_empty() {
        true => Err(format!("the {what} holds no certificate")),
        false => Ok(certs),
    }
}

/// The trusted roots: the `TrustStore`, or else the public web roots.
fn roots(trust_pem: Option<&String>) -> Result<RootCertStore, String> {
    let Some(pem) = trust_pem else {
        let roots = webpki_roots::TLS_SERVER_ROOTS.iter().cloned();
        return Ok(RootCertStore::from_iter(roots));
    };
    let mut roots = RootCertStore::empty();
    roots.add_parsable_certificates(certs(pem, "truststore")?);
    Ok(roots)
}

fn verifier(tls: &TlsOptions, provider: Arc<CryptoProvider>) -> Result<Checked, String> {
    let ignore = tls.ignore_validation_errors && !tls.enforce;
    let roots = match ignore {
        true => None,
        false => Some(Arc::new(roots(tls.trust_pem.as_ref())?)),
    };
    let name = NameCheck::common_name(tls.common_name.as_deref(), tls.wildcard_match);
    Ok(Checked {
        roots,
        name,
        provider,
    })
}

pub fn config(tls: Option<&TlsOptions>) -> Result<ClientConfig, String> {
    let none = TlsOptions::default();
    let tls = tls.unwrap_or(&none);
    let provider = Arc::new(provider(&tls.ciphers)?);
    let builder = ClientConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(&versions(&tls.protocols)?)
        .map_err(|e| e.to_string())?;
    let builder = builder
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier(tls, provider)?));
    let mut config = match (&tls.client_cert_pem, &tls.client_key_pem) {
        (Some(cert), Some(key)) => {
            let key = PrivateKeyDer::from_pem_slice(key.as_bytes());
            let key = key.map_err(|e| format!("bad key in the keystore: {e}"))?;
            let config = builder.with_client_auth_cert(certs(cert, "keystore")?, key);
            config.map_err(|e| format!("bad certificate or key in the keystore: {e}"))?
        }
        _ => builder.with_no_client_auth(),
    };
    if tls.no_session_resumption {
        config.resumption = Resumption::disabled();
    }
    Ok(config)
}
