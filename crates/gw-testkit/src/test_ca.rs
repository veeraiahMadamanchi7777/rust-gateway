//! A certificate authority made for one test: it issues server and
//! client certificates for TLS scenarios.

use rcgen::{
    BasicConstraints, Certificate, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa,
    KeyPair,
};

pub struct TestCa {
    cert: Certificate,
    key: KeyPair,
}

/// A certificate and its private key, as PEM and (the certificate) DER.
#[derive(Debug, Clone)]
pub struct Issued {
    pub cert_pem: String,
    pub key_pem: String,
    pub cert_der: Vec<u8>,
}

fn params(common_name: &str, names: &[&str]) -> CertificateParams {
    let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    let mut params = CertificateParams::new(names).expect("valid names");
    params
        .distinguished_name
        .push(DnType::CommonName, common_name);
    params
}

fn leaf(common_name: &str, names: &[&str]) -> CertificateParams {
    let mut params = params(common_name, names);
    params.extended_key_usages = vec![
        ExtendedKeyUsagePurpose::ServerAuth,
        ExtendedKeyUsagePurpose::ClientAuth,
    ];
    params
}

/// A certificate that signs itself, issued by no CA.
pub fn self_signed(common_name: &str, names: &[&str]) -> Issued {
    let key = KeyPair::generate().expect("a key");
    let cert = leaf(common_name, names).self_signed(&key);
    let cert = cert.expect("a self-signed certificate");
    Issued {
        cert_pem: cert.pem(),
        key_pem: key.serialize_pem(),
        cert_der: cert.der().to_vec(),
    }
}

impl TestCa {
    pub fn new(common_name: &str) -> TestCa {
        let mut params = params(common_name, &[]);
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let key = KeyPair::generate().expect("a key");
        let cert = params.self_signed(&key).expect("a CA certificate");
        TestCa { cert, key }
    }

    /// The CA certificate, as a truststore holds it.
    pub fn pem(&self) -> String {
        self.cert.pem()
    }

    /// A certificate for `common_name`, valid for the given DNS names
    /// and for both server and client authentication.
    pub fn issue(&self, common_name: &str, names: &[&str]) -> Issued {
        self.sign(leaf(common_name, names))
    }

    /// As [`issue`](Self::issue), but it expired a year ago.
    pub fn issue_expired(&self, common_name: &str, names: &[&str]) -> Issued {
        let mut params = leaf(common_name, names);
        params.not_before = rcgen::date_time_ymd(2020, 1, 1);
        params.not_after = rcgen::date_time_ymd(2021, 1, 1);
        self.sign(params)
    }

    fn sign(&self, params: CertificateParams) -> Issued {
        let key = KeyPair::generate().expect("a key");
        let cert = params.signed_by(&key, &self.cert, &self.key);
        let cert = cert.expect("a signed certificate");
        Issued {
            cert_pem: cert.pem(),
            key_pem: key.serialize_pem(),
            cert_der: cert.der().to_vec(),
        }
    }
}
