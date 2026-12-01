//! Key configuration of the JWT policies: `<SecretKey>`, `<PrivateKey>`
//! and `<PublicKey>`, checked against the algorithm at deployment and
//! resolved from flow variables per request.

use super::faults::{self, refuse, Refusal};
use gw_core::ports::OutboundRequest;
use gw_core::{ConfigError, Message, MessageContext, Variables};
use gw_kit::{decode_bytes, normalize_name, variable_text, ElementReader, JwtKey, RefOrValue};
use std::time::Duration;

pub const ALGORITHMS: [&str; 11] = [
    "HS256", "HS384", "HS512", "RS256", "RS384", "RS512", "PS256", "PS384", "PS512", "ES256",
    "ES384",
];

pub enum KeyConfig {
    Secret { reference: String, encoding: String },
    Private { reference: String },
    PublicPem { reference: String },
    Jwks(RefOrValue<String>),
    JwksUri(String),
}

/// `<Value ref="..."/>` of a key element, with the deployment checks.
pub(super) fn value_ref(key: &ElementReader, private: bool) -> Result<String, ConfigError> {
    let name = key.element().name.clone();
    let error = |code: &str| ConfigError::new(&name, format!("<{name}> is invalid ({code})"));
    let value = key
        .child("Value")
        .ok_or_else(|| error("InvalidKeyConfiguration"))?;
    let reference = value.attr("ref").filter(|r| !r.is_empty());
    let reference = reference.ok_or_else(|| error("EmptyElementForKeyConfiguration"))?;
    if private && !reference.starts_with("private.") {
        return Err(error("InvalidVariableNameForSecret"));
    }
    Ok(reference.to_string())
}

fn public(key: &ElementReader) -> Result<KeyConfig, ConfigError> {
    if let Some(jwks) = key.child("JWKS") {
        return Ok(match jwks.attr("uri") {
            Some(uri) => KeyConfig::JwksUri(uri.to_string()),
            None => {
                let inline = Some(jwks.element().text.clone()).filter(|t| !t.is_empty());
                KeyConfig::Jwks(RefOrValue::new(jwks.attr("ref"), inline))
            }
        });
    }
    if key.child("Certificate").is_some() {
        return Err(key.error("Certificate", "is not supported; use <Value> or <JWKS>"));
    }
    Ok(KeyConfig::PublicPem {
        reference: value_ref(key, false)?,
    })
}

impl KeyConfig {
    /// Read the key element that fits the algorithms. `signing` is true
    /// for GenerateJWT, which needs the private half of a key pair.
    pub fn read(
        policy: &ElementReader,
        algorithms: &[String],
        signing: bool,
    ) -> Result<KeyConfig, ConfigError> {
        let symmetric = algorithms.iter().all(|a| a.starts_with("HS"));
        let (wanted, other) = match (symmetric, signing) {
            (true, _) => (
                "SecretKey",
                if signing { "PrivateKey" } else { "PublicKey" },
            ),
            (false, true) => ("PrivateKey", "SecretKey"),
            (false, false) => ("PublicKey", "SecretKey"),
        };
        if policy.child(other).is_some() {
            let problem = "does not fit the algorithm (InvalidConfigurationForActionAndAlgorithm)";
            return Err(policy.error(other, problem));
        }
        let missing = "is required for the algorithm (MissingConfigurationElement)";
        let key = policy
            .child(wanted)
            .ok_or_else(|| policy.error(wanted, missing))?;
        match wanted {
            "SecretKey" => Ok(KeyConfig::Secret {
                reference: value_ref(&key, true)?,
                encoding: normalize_name(key.attr("encoding").unwrap_or("utf8")),
            }),
            "PrivateKey" => Ok(KeyConfig::Private {
                reference: value_ref(&key, true)?,
            }),
            _ => public(&key),
        }
    }

    /// The key for one request. `algorithm` decides the minimum length
    /// of a shared secret.
    pub async fn resolve(&self, ctx: &MessageContext, algorithm: &str) -> Result<JwtKey, Refusal> {
        let var = |name: &str, spec| variable_text(ctx, name).ok_or_else(|| refuse(spec, name));
        match self {
            KeyConfig::Secret {
                reference,
                encoding,
            } => {
                let text = var(reference, faults::INVALID_SECRET_KEY)?;
                let bytes = decode_bytes(encoding, &text);
                let bytes = bytes.ok_or_else(|| refuse(faults::INVALID_SECRET_KEY, reference))?;
                let minimum = algorithm
                    .trim_start_matches("HS")
                    .parse::<usize>()
                    .unwrap_or(0)
                    / 8;
                match bytes.len() >= minimum {
                    true => Ok(JwtKey::Secret(bytes)),
                    false => Err(refuse(faults::INSUFFICIENT_KEY_LENGTH, algorithm)),
                }
            }
            KeyConfig::Private { reference } => Ok(JwtKey::PrivatePem(var(
                reference,
                faults::INVALID_PRIVATE_KEY,
            )?)),
            KeyConfig::PublicPem { reference } => Ok(JwtKey::PublicPem(var(
                reference,
                faults::INVALID_PUBLIC_KEY,
            )?)),
            KeyConfig::Jwks(jwks) => {
                let json = jwks.resolve(ctx as &dyn Variables);
                let missing = || refuse(faults::INVALID_KEY_CONFIGURATION, "JWKS is not set");
                Ok(JwtKey::Jwks(json.ok_or_else(missing)?))
            }
            KeyConfig::JwksUri(uri) => fetch_jwks(ctx, uri).await.map(JwtKey::Jwks),
        }
    }
}

/// Fetch a key set from its URI through the gateway's HTTP client.
pub(super) async fn fetch_jwks(ctx: &MessageContext, uri: &str) -> Result<String, Refusal> {
    let unreachable = |reason: String| refuse(faults::INVALID_KEY_CONFIGURATION, reason);
    let services = ctx.services().map_err(|f| unreachable(f.message))?;
    let request = OutboundRequest {
        url: uri.to_string(),
        message: Message::request("GET", ""),
        timeout: Duration::from_secs(10),
    };
    let response = services
        .http
        .send(request)
        .await
        .map_err(|e| unreachable(e.to_string()))?;
    match response.status {
        200..=299 => Ok(response.content()),
        status => Err(unreachable(format!("{uri} answered {status}"))),
    }
}
