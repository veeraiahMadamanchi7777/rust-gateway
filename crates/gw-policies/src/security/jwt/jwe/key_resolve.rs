//! The key of an encrypted JWT for one request, from the flow variables
//! the configuration names. Key material is never put in a fault message.

use super::super::faults::{self, refuse, Refusal};
use super::super::keys::fetch_jwks;
use super::keys::{JweKeyConfig, PublicSource};
use gw_core::{MessageContext, Variables};
use gw_kit::jwe::{JweKey, PemKey};
use gw_kit::{decode_bytes, variable_text, RefOrValue};
use serde_json::Value;

fn var(ctx: &MessageContext, name: &str, spec: gw_kit::FaultSpec) -> Result<String, Refusal> {
    variable_text(ctx, name).ok_or_else(|| refuse(spec, format!("{name} is not set")))
}

fn given(value: &RefOrValue<String>, ctx: &MessageContext) -> Result<String, Refusal> {
    let missing = || refuse(faults::INVALID_PUBLIC_KEY, "the public key is not set");
    value.resolve(ctx as &dyn Variables).ok_or_else(missing)
}

/// The key of a set whose `kid` is `id`, as JSON.
fn from_set(json: &str, id: &str) -> Result<JweKey, Refusal> {
    let set: Value = serde_json::from_str(json)
        .map_err(|_| refuse(faults::INVALID_KEY_CONFIGURATION, "the JWKS is not JSON"))?;
    let keys = set
        .get("keys")
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    let mut found = keys.filter(|k| k.get("kid").and_then(Value::as_str) == Some(id));
    let key = found
        .next()
        .ok_or_else(|| refuse(faults::NO_MATCHING_PUBLIC_KEY, id))?;
    Ok(JweKey::Jwk(key.to_string()))
}

async fn public(
    ctx: &MessageContext,
    source: &PublicSource,
    id: Option<&str>,
) -> Result<JweKey, Refusal> {
    let pem = |text: String| {
        PemKey::public(&text)
            .map(JweKey::Public)
            .map_err(|e| refuse(faults::INVALID_PUBLIC_KEY, format!("{e:?}")))
    };
    let id = id.unwrap_or_default();
    match source {
        PublicSource::Value(value) | PublicSource::Certificate(value) => pem(given(value, ctx)?),
        PublicSource::Jwks(value) => from_set(&given(value, ctx)?, id),
        PublicSource::JwksUri(uri) => from_set(&fetch_jwks(ctx, uri).await?, id),
        PublicSource::JwksUriRef(name) => {
            let uri = var(ctx, name, faults::INVALID_KEY_CONFIGURATION)?;
            from_set(&fetch_jwks(ctx, &uri).await?, id)
        }
    }
}

fn bytes(ctx: &MessageContext, name: &str, encoding: &str) -> Result<Vec<u8>, Refusal> {
    let text = var(ctx, name, faults::INVALID_SECRET_KEY)?;
    let text = match encoding {
        "hex" | "base16" => text.split_whitespace().collect(),
        _ => text,
    };
    decode_bytes(encoding, &text).ok_or_else(|| {
        refuse(
            faults::INVALID_SECRET_KEY,
            format!("{name} is not {encoding}"),
        )
    })
}

fn private(
    ctx: &MessageContext,
    reference: &str,
    password: Option<&str>,
) -> Result<JweKey, Refusal> {
    let text = var(ctx, reference, faults::INVALID_PRIVATE_KEY)?;
    let password = match password {
        Some(name) => Some(var(ctx, name, faults::INVALID_PRIVATE_KEY)?),
        None => None,
    };
    let key = PemKey::private(&text, password.as_deref());
    key.map(JweKey::Private)
        .map_err(|e| refuse(faults::INVALID_PRIVATE_KEY, format!("{e:?}")))
}

fn password(
    ctx: &MessageContext,
    reference: &str,
    salt_length: usize,
    iterations: usize,
) -> Result<JweKey, Refusal> {
    let password = var(ctx, reference, faults::INVALID_PASSWORD_KEY)?.into_bytes();
    Ok(JweKey::Password {
        password,
        salt_length,
        iterations,
    })
}

impl JweKeyConfig {
    /// The key, and the key id to put in the header (GenerateJWT).
    pub async fn resolve(&self, ctx: &MessageContext) -> Result<(JweKey, Option<String>), Refusal> {
        let kid = |id: &Option<RefOrValue<String>>| {
            id.as_ref().and_then(|i| i.resolve(ctx as &dyn Variables))
        };
        match self {
            JweKeyConfig::Public { source, id } => {
                let kid = kid(id);
                Ok((public(ctx, source, kid.as_deref()).await?, kid))
            }
            JweKeyConfig::Private {
                reference,
                password,
            } => Ok((private(ctx, reference, password.as_deref())?, None)),
            JweKeyConfig::Secret {
                reference,
                encoding,
                id,
            } => Ok((JweKey::Secret(bytes(ctx, reference, encoding)?), kid(id))),
            JweKeyConfig::Password {
                reference,
                salt_length,
                iterations,
                id,
            } => Ok((
                password(ctx, reference, *salt_length, *iterations)?,
                kid(id),
            )),
            JweKeyConfig::Direct {
                reference,
                encoding,
                id,
            } => Ok((JweKey::Direct(bytes(ctx, reference, encoding)?), kid(id))),
        }
    }
}
