//! PEM keys for the JWE algorithms: what kind of key a PEM holds (RSA or
//! an elliptic curve, and which curve), a password-protected PKCS #8 key
//! opened with its password, and the public key of an X.509 certificate.

use super::JweError;
use pkcs8::der::pem::{self, LineEnding};
use pkcs8::der::{Decode, Encode};
use pkcs8::{EncryptedPrivateKeyInfoRef, ObjectIdentifier, PrivateKeyInfoRef};
use spki::{AlgorithmIdentifierRef, SubjectPublicKeyInfoRef};

const RSA: &str = "1.2.840.113549.1.1.1";
const EC: &str = "1.2.840.10045.2.1";
const CURVES: [(&str, &str); 3] = [
    ("1.2.840.10045.3.1.7", "P-256"),
    ("1.3.132.0.34", "P-384"),
    ("1.3.132.0.35", "P-521"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyKind {
    Rsa,
    /// An elliptic curve key, with its curve when it is known.
    Ec(Option<&'static str>),
    Other,
}

/// A key as PEM text josekit can read, and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PemKey {
    pub pem: String,
    pub kind: KeyKind,
}

fn invalid(what: &str) -> JweError {
    JweError::InvalidKey(what.to_string())
}

fn kind_of(algorithm: &AlgorithmIdentifierRef) -> KeyKind {
    match algorithm.oid.to_string().as_str() {
        RSA => KeyKind::Rsa,
        EC => {
            let curve: Option<ObjectIdentifier> = algorithm.parameters_oid().ok();
            let curve = curve.map(|oid| oid.to_string());
            let named = CURVES
                .iter()
                .find(|(oid, _)| Some(*oid) == curve.as_deref());
            KeyKind::Ec(named.map(|(_, name)| *name))
        }
        _ => KeyKind::Other,
    }
}

fn pkcs8_private(der: &[u8]) -> Result<PemKey, JweError> {
    let info = PrivateKeyInfoRef::from_der(der).map_err(|_| invalid("not a PKCS #8 key"))?;
    let kind = kind_of(&info.algorithm);
    let pem = pem::encode_string("PRIVATE KEY", LineEnding::LF, der)
        .map_err(|_| invalid("cannot encode the key"))?;
    Ok(PemKey { pem, kind })
}

fn spki_public(der: &[u8]) -> Result<PemKey, JweError> {
    let info = SubjectPublicKeyInfoRef::from_der(der).map_err(|_| invalid("not a public key"))?;
    let kind = kind_of(&info.algorithm);
    let pem = pem::encode_string("PUBLIC KEY", LineEnding::LF, der)
        .map_err(|_| invalid("cannot encode the key"))?;
    Ok(PemKey { pem, kind })
}

/// The public key inside a certificate. Validity dates and the chain are
/// not checked, as Apigee does not check them either.
fn certificate_key(der: &[u8]) -> Result<PemKey, JweError> {
    let certificate =
        x509_cert::Certificate::from_der(der).map_err(|_| invalid("not a certificate"))?;
    let spki = certificate.tbs_certificate().subject_public_key_info();
    let der = spki
        .to_der()
        .map_err(|_| invalid("cannot encode the key"))?;
    spki_public(&der)
}

impl PemKey {
    /// A private key: PKCS #8 (`PRIVATE KEY`, or `ENCRYPTED PRIVATE KEY`
    /// with `password`), PKCS #1 RSA or SEC1 EC.
    pub fn private(text: &str, password: Option<&str>) -> Result<PemKey, JweError> {
        let (label, der) = pem::decode_vec(text.trim().as_bytes())
            .map_err(|_| invalid("not a PEM private key"))?;
        match label {
            "PRIVATE KEY" => pkcs8_private(&der),
            "ENCRYPTED PRIVATE KEY" => {
                let password = password.ok_or_else(|| invalid("the key needs a password"))?;
                let info = EncryptedPrivateKeyInfoRef::from_der(&der)
                    .map_err(|_| invalid("not an encrypted PKCS #8 key"))?;
                let plain = info
                    .decrypt(password)
                    .map_err(|_| invalid("the password does not open the key"))?;
                pkcs8_private(plain.as_bytes())
            }
            "RSA PRIVATE KEY" => Ok(PemKey {
                pem: text.trim().into(),
                kind: KeyKind::Rsa,
            }),
            "EC PRIVATE KEY" => Ok(PemKey {
                pem: text.trim().into(),
                kind: KeyKind::Ec(None),
            }),
            _ => Err(invalid("not a private key")),
        }
    }

    /// A public key: SubjectPublicKeyInfo (`PUBLIC KEY`), PKCS #1 RSA, or
    /// the key of a `CERTIFICATE`.
    pub fn public(text: &str) -> Result<PemKey, JweError> {
        let (label, der) =
            pem::decode_vec(text.trim().as_bytes()).map_err(|_| invalid("not a PEM public key"))?;
        match label {
            "PUBLIC KEY" => spki_public(&der),
            "RSA PUBLIC KEY" => Ok(PemKey {
                pem: text.trim().into(),
                kind: KeyKind::Rsa,
            }),
            "CERTIFICATE" => certificate_key(&der),
            _ => Err(invalid("not a public key")),
        }
    }
}
