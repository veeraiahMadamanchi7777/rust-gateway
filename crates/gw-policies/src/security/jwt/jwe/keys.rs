//! The key elements of an encrypted JWT, read and checked at deployment:
//! `<PublicKey>` (GenerateJWT) or `<PrivateKey>` (VerifyJWT) for
//! RSA-OAEP-256 and ECDH-ES*, `<SecretKey>` for A*KW and A*GCMKW,
//! `<PasswordKey>` for PBES2-*, `<DirectKey>` for `dir`.

use super::super::keys::value_ref;
use gw_core::ConfigError;
use gw_kit::{normalize_name, ElementReader, RefOrValue};

/// Where the public key for encrypting comes from.
pub enum PublicSource {
    Value(RefOrValue<String>),
    Certificate(RefOrValue<String>),
    Jwks(RefOrValue<String>),
    JwksUri(String),
    JwksUriRef(String),
}

pub enum JweKeyConfig {
    Public {
        source: PublicSource,
        id: Option<RefOrValue<String>>,
    },
    Private {
        reference: String,
        password: Option<String>,
    },
    Secret {
        reference: String,
        encoding: String,
        id: Option<RefOrValue<String>>,
    },
    Password {
        reference: String,
        salt_length: usize,
        iterations: usize,
        id: Option<RefOrValue<String>>,
    },
    Direct {
        reference: String,
        encoding: String,
        id: Option<RefOrValue<String>>,
    },
}

const KEY_ELEMENTS: [&str; 5] = [
    "PublicKey",
    "PrivateKey",
    "SecretKey",
    "PasswordKey",
    "DirectKey",
];

/// The element a key algorithm needs.
fn wanted(algorithm: &str, generating: bool) -> &'static str {
    match algorithm {
        "dir" => "DirectKey",
        a if a.starts_with("PBES2") => "PasswordKey",
        a if a.starts_with('A') => "SecretKey",
        _ if generating => "PublicKey",
        _ => "PrivateKey",
    }
}

fn text_or_ref(element: &ElementReader) -> RefOrValue<String> {
    let literal = Some(element.element().text.trim().to_string()).filter(|t| !t.is_empty());
    RefOrValue::new(element.attr("ref"), literal)
}

fn public(key: &ElementReader) -> Result<PublicSource, ConfigError> {
    if let Some(jwks) = key.child("JWKS") {
        if key.child("Id").is_none() {
            return Err(key.error("Id", "is required with <JWKS> (InvalidKeyConfiguration)"));
        }
        return Ok(match (jwks.attr("uri"), jwks.attr("uriRef")) {
            (Some(uri), _) => PublicSource::JwksUri(uri.to_string()),
            (None, Some(var)) => PublicSource::JwksUriRef(var.to_string()),
            (None, None) => PublicSource::Jwks(text_or_ref(&jwks)),
        });
    }
    if let Some(certificate) = key.child("Certificate") {
        return Ok(PublicSource::Certificate(text_or_ref(&certificate)));
    }
    let value = key.child("Value");
    let value = value.ok_or_else(|| key.error("Value", "is required (InvalidKeyConfiguration)"))?;
    Ok(PublicSource::Value(text_or_ref(&value)))
}

fn private(key: &ElementReader) -> Result<JweKeyConfig, ConfigError> {
    let password = match key.child("Password") {
        None => None,
        Some(p) => match p.attr("ref").filter(|r| r.starts_with("private.")) {
            Some(reference) => Some(reference.to_string()),
            None => {
                return Err(key.error(
                    "Password",
                    "must name a private. variable (InvalidSecretInConfig)",
                ))
            }
        },
    };
    Ok(JweKeyConfig::Private {
        reference: value_ref(key, true)?,
        password,
    })
}

fn count(
    key: &ElementReader,
    child: &str,
    default: usize,
    least: usize,
) -> Result<usize, ConfigError> {
    let Some(text) = key.text(child) else {
        return Ok(default);
    };
    match text.trim().parse::<usize>() {
        Ok(n) if n >= least => Ok(n),
        _ => Err(key.error(
            child,
            &format!("must be a whole number of at least {least}"),
        )),
    }
}

fn direct(
    key: &ElementReader,
    id: Option<RefOrValue<String>>,
) -> Result<JweKeyConfig, ConfigError> {
    let encoding = key
        .child("Value")
        .and_then(|v| v.attr("encoding").map(normalize_name));
    Ok(JweKeyConfig::Direct {
        reference: value_ref(key, true)?,
        encoding: encoding.unwrap_or_else(|| "base64".into()),
        id,
    })
}

fn element(key: &ElementReader, name: &str, generating: bool) -> Result<JweKeyConfig, ConfigError> {
    let id = if generating {
        RefOrValue::read(key, "Id")?
    } else {
        None
    };
    match name {
        "PublicKey" => Ok(JweKeyConfig::Public {
            source: public(key)?,
            id,
        }),
        "PrivateKey" => private(key),
        "SecretKey" => Ok(JweKeyConfig::Secret {
            reference: value_ref(key, true)?,
            encoding: normalize_name(key.attr("encoding").unwrap_or("utf8")),
            id,
        }),
        "PasswordKey" => Ok(JweKeyConfig::Password {
            reference: value_ref(key, true)?,
            salt_length: count(key, "SaltLength", 8, 8)?,
            iterations: count(key, "PBKDF2Iterations", 10_000, 1000)?,
            id,
        }),
        _ => direct(key, id),
    }
}

impl JweKeyConfig {
    /// Read the key element `algorithm` needs; any other key element is
    /// refused, as Apigee refuses a key element of the wrong family.
    pub fn read(
        policy: &ElementReader,
        algorithm: &str,
        generating: bool,
    ) -> Result<JweKeyConfig, ConfigError> {
        let name = wanted(algorithm, generating);
        let missing = "is required for the algorithm (MissingConfigurationElement)";
        let key = policy
            .child(name)
            .ok_or_else(|| policy.error(name, missing))?;
        let other = KEY_ELEMENTS
            .iter()
            .find(|e| **e != name && policy.child(e).is_some());
        if let Some(other) = other {
            let problem = "does not fit the algorithm (InvalidConfigurationForActionAndAlgorithm)";
            return Err(policy.error(other, problem));
        }
        element(&key, name, generating)
    }
}
