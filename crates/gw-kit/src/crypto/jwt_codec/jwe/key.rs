//! JWE keys as the policies configure them, and the josekit encrypter or
//! decrypter each one gives for a key encryption algorithm.

use super::{JweError, KeyKind, PemKey};
use josekit::jwe::{self, JweEncrypter};
use josekit::jwk::Jwk;
use josekit::JoseError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JweKey {
    /// For RSA-OAEP-256 and ECDH-ES*, when encrypting.
    Public(PemKey),
    /// One JSON Web Key (from a key set, chosen by id), when encrypting.
    Jwk(String),
    /// For RSA-OAEP-256 and ECDH-ES*, when decrypting.
    Private(PemKey),
    /// For A*KW and A*GCMKW.
    Secret(Vec<u8>),
    /// For PBES2-*; the salt length and iteration count to use or expect.
    Password {
        password: Vec<u8>,
        salt_length: usize,
        iterations: usize,
    },
    /// The content encryption key itself, for `dir`.
    Direct(Vec<u8>),
}

type Encrypter = Box<dyn JweEncrypter>;

fn bad_key(error: JoseError) -> JweError {
    JweError::encryption(error)
}

fn misfit() -> JweError {
    JweError::InvalidKey("the key does not fit the algorithm".into())
}

/// The PEM of an asymmetric key, when its kind fits the algorithm.
pub(super) fn fitting<'a>(key: &'a PemKey, algorithm: &str) -> Result<&'a str, JweError> {
    let rsa = algorithm == "RSA-OAEP-256";
    match (&key.kind, rsa) {
        (KeyKind::Rsa, true) | (KeyKind::Ec(_), false) => Ok(&key.pem),
        _ => Err(JweError::WrongKeyType(format!(
            "the key does not fit {algorithm}"
        ))),
    }
}

pub(super) fn ecdh(algorithm: &str) -> Option<jwe::alg::ecdh_es::EcdhEsJweAlgorithm> {
    Some(match algorithm {
        "ECDH-ES" => jwe::ECDH_ES,
        "ECDH-ES+A128KW" => jwe::ECDH_ES_A128KW,
        "ECDH-ES+A192KW" => jwe::ECDH_ES_A192KW,
        "ECDH-ES+A256KW" => jwe::ECDH_ES_A256KW,
        _ => return None,
    })
}

pub(super) fn aes_kw(algorithm: &str) -> Option<jwe::alg::aeskw::AeskwJweAlgorithm> {
    Some(match algorithm {
        "A128KW" => jwe::A128KW,
        "A192KW" => jwe::A192KW,
        "A256KW" => jwe::A256KW,
        _ => return None,
    })
}

pub(super) fn aes_gcm_kw(algorithm: &str) -> Option<jwe::alg::aesgcmkw::AesgcmkwJweAlgorithm> {
    Some(match algorithm {
        "A128GCMKW" => jwe::A128GCMKW,
        "A192GCMKW" => jwe::A192GCMKW,
        "A256GCMKW" => jwe::A256GCMKW,
        _ => return None,
    })
}

pub(super) fn pbes2(
    algorithm: &str,
) -> Option<jwe::alg::pbes2_hmac_aeskw::Pbes2HmacAeskwJweAlgorithm> {
    Some(match algorithm {
        "PBES2-HS256+A128KW" => jwe::PBES2_HS256_A128KW,
        "PBES2-HS384+A192KW" => jwe::PBES2_HS384_A192KW,
        "PBES2-HS512+A256KW" => jwe::PBES2_HS512_A256KW,
        _ => return None,
    })
}

fn asymmetric_encrypter(key: &JweKey, algorithm: &str) -> Result<Encrypter, JweError> {
    let jwk = |json: &str| Jwk::from_bytes(json.as_bytes()).map_err(bad_key);
    let rsa = jwe::RSA_OAEP_256;
    if algorithm != "RSA-OAEP-256" && ecdh(algorithm).is_none() {
        return Err(misfit());
    }
    match (key, ecdh(algorithm)) {
        (JweKey::Public(pem), None) => Ok(Box::new(
            rsa.encrypter_from_pem(fitting(pem, algorithm)?)
                .map_err(bad_key)?,
        )),
        (JweKey::Public(pem), Some(ec)) => Ok(Box::new(
            ec.encrypter_from_pem(fitting(pem, algorithm)?)
                .map_err(bad_key)?,
        )),
        (JweKey::Jwk(json), None) => Ok(Box::new(
            rsa.encrypter_from_jwk(&jwk(json)?).map_err(bad_key)?,
        )),
        (JweKey::Jwk(json), Some(ec)) => Ok(Box::new(
            ec.encrypter_from_jwk(&jwk(json)?).map_err(bad_key)?,
        )),
        _ => Err(misfit()),
    }
}

fn password_encrypter(key: &JweKey, algorithm: &str) -> Result<Encrypter, JweError> {
    let (
        JweKey::Password {
            password,
            salt_length,
            iterations,
        },
        Some(alg),
    ) = (key, pbes2(algorithm))
    else {
        return Err(misfit());
    };
    if *salt_length < 8 || *iterations < 1000 {
        return Err(JweError::InvalidKey(
            "salt length or iteration count too small".into(),
        ));
    }
    let mut encrypter = alg.encrypter_from_bytes(password).map_err(bad_key)?;
    encrypter.set_salt_len(*salt_length);
    encrypter.set_iter_count(*iterations);
    Ok(Box::new(encrypter))
}

impl JweKey {
    pub(super) fn encrypter(&self, algorithm: &str) -> Result<Encrypter, JweError> {
        match self {
            JweKey::Secret(bytes) => {
                if let Some(alg) = aes_kw(algorithm) {
                    return Ok(Box::new(alg.encrypter_from_bytes(bytes).map_err(bad_key)?));
                }
                let alg = aes_gcm_kw(algorithm).ok_or_else(misfit)?;
                Ok(Box::new(alg.encrypter_from_bytes(bytes).map_err(bad_key)?))
            }
            JweKey::Direct(bytes) if algorithm == "dir" => Ok(Box::new(
                jwe::Dir.encrypter_from_bytes(bytes).map_err(bad_key)?,
            )),
            JweKey::Password { .. } => password_encrypter(self, algorithm),
            JweKey::Public(_) | JweKey::Jwk(_) => asymmetric_encrypter(self, algorithm),
            _ => Err(misfit()),
        }
    }
}
