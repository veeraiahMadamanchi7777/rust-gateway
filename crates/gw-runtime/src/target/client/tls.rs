//! The rustls configuration for one backend's `TlsOptions`.

use gw_core::ports::TlsOptions;
use hyper_rustls::ConfigBuilderExt;
use std::sync::Arc;
use tokio_rustls::rustls::client::danger::{
    HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier,
};
use tokio_rustls::rustls::crypto::{ring, CryptoProvider};
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};
use tokio_rustls::rustls::{
    version, ClientConfig, DigitallySignedStruct, Error, RootCertStore, SignatureScheme,
    SupportedProtocolVersion,
};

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

/// `IgnoreValidationErrors`: any certificate is accepted; the handshake
/// signatures are still checked.
#[derive(Debug)]
struct AcceptAny(Arc<CryptoProvider>);

impl ServerCertVerifier for AcceptAny {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let algorithms = &self.0.signature_verification_algorithms;
        tokio_rustls::rustls::crypto::verify_tls12_signature(message, cert, dss, algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let algorithms = &self.0.signature_verification_algorithms;
        tokio_rustls::rustls::crypto::verify_tls13_signature(message, cert, dss, algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

pub fn config(tls: Option<&TlsOptions>) -> Result<ClientConfig, String> {
    let none = TlsOptions::default();
    let tls = tls.unwrap_or(&none);
    let provider = Arc::new(provider(&tls.ciphers)?);
    let builder = ClientConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(&versions(&tls.protocols)?)
        .map_err(|e| e.to_string())?;
    let builder = match (&tls.trust_pem, tls.ignore_validation_errors && !tls.enforce) {
        (_, true) => builder
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AcceptAny(provider))),
        (None, false) => builder.with_webpki_roots(),
        (Some(pem), false) => {
            let mut roots = RootCertStore::empty();
            roots.add_parsable_certificates(certs(pem, "truststore")?);
            builder.with_root_certificates(roots)
        }
    };
    let (Some(cert), Some(key)) = (&tls.client_cert_pem, &tls.client_key_pem) else {
        return Ok(builder.with_no_client_auth());
    };
    let key = PrivateKeyDer::from_pem_slice(key.as_bytes());
    let key = key.map_err(|e| format!("bad key in the keystore: {e}"))?;
    let config = builder.with_client_auth_cert(certs(cert, "keystore")?, key);
    config.map_err(|e| format!("bad certificate or key in the keystore: {e}"))
}
