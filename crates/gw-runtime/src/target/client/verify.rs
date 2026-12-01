//! Checks a backend's certificate in two parts: the chain (skipped with
//! `IgnoreValidationErrors`) and the name, which is always checked,
//! against the host or against `CommonName`.

use std::sync::Arc;
use tokio_rustls::rustls::client::danger::{
    HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier,
};
use tokio_rustls::rustls::client::{verify_server_cert_signed_by_trust_anchor, verify_server_name};
use tokio_rustls::rustls::crypto::{
    verify_tls12_signature, verify_tls13_signature, CryptoProvider,
};
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use tokio_rustls::rustls::server::ParsedCertificate;
use tokio_rustls::rustls::{
    CertificateError, DigitallySignedStruct, Error, RootCertStore, SignatureScheme,
};

/// What the certificate's names must match.
#[derive(Debug)]
pub enum NameCheck {
    /// The host of the URL.
    Host,
    Fixed(ServerName<'static>),
    /// A `CommonName` no certificate can carry.
    Never,
}

impl NameCheck {
    /// `CommonName`; with `wildcard`, a leading `*.` matches a wildcard
    /// certificate for that domain, checked with a name inside it.
    pub fn common_name(name: Option<&str>, wildcard: bool) -> NameCheck {
        let Some(name) = name.map(str::trim) else {
            return NameCheck::Host;
        };
        let name = match (wildcard, name.strip_prefix("*.")) {
            (true, Some(domain)) => format!("wildcard-match.{domain}"),
            _ => name.to_string(),
        };
        match ServerName::try_from(name) {
            Ok(parsed) if !parsed.to_str().contains('*') => NameCheck::Fixed(parsed),
            _ => NameCheck::Never,
        }
    }
}

#[derive(Debug)]
pub struct Checked {
    /// `None` when validation errors are ignored.
    pub roots: Option<Arc<RootCertStore>>,
    pub name: NameCheck,
    pub provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for Checked {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        _ocsp: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        let cert = ParsedCertificate::try_from(end_entity)?;
        if let Some(roots) = &self.roots {
            let algorithms = self.provider.signature_verification_algorithms.all;
            verify_server_cert_signed_by_trust_anchor(
                &cert,
                roots,
                intermediates,
                now,
                algorithms,
            )?;
        }
        match &self.name {
            NameCheck::Host => verify_server_name(&cert, server_name)?,
            NameCheck::Fixed(name) => verify_server_name(&cert, name)?,
            NameCheck::Never => return Err(CertificateError::NotValidForName.into()),
        }
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        verify_tls12_signature(message, cert, dss, algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        verify_tls13_signature(message, cert, dss, algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        let algorithms = &self.provider.signature_verification_algorithms;
        algorithms.supported_schemes()
    }
}
