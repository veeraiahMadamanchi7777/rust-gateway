//! GenerateJWT: builds a signed JWT (`<Algorithm>`) or an encrypted one
//! (`<Algorithms>`) from configured claims and writes it to a variable.

mod parts;

use super::claims::{self, ClaimSpec, Container};
use super::faults::{self, fail, refuse, Refusal};
use super::jwe::faults as jwe_faults;
use super::jwe::keys::JweKeyConfig;
use super::keys::KeyConfig;
use super::mode::Mode;
use super::time::{epoch_seconds, parse_duration};
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{jwe, ElementReader, JwtCodec, JwtError, RefOrValue};
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

/// The key of a signed JWT and its `kid`, or the key of an encrypted one.
pub(super) enum Keys {
    Signed {
        key: KeyConfig,
        id: Option<RefOrValue<String>>,
    },
    Encrypted(JweKeyConfig),
    None,
}

pub(super) struct GenerateJwt {
    pub name: String,
    pub mode: Mode,
    pub keys: Keys,
    /// `iss`, `sub` and `aud`, when configured.
    pub registered: Vec<(&'static str, RefOrValue<String>)>,
    /// `<Id>`: a value, or empty for a generated UUID.
    pub id: Option<Option<RefOrValue<String>>>,
    pub expires_in: Option<Duration>,
    pub not_before: Option<Duration>,
    pub claims: Vec<ClaimSpec>,
    pub headers: Vec<ClaimSpec>,
    /// `<CriticalHeaders>`: the names put in the `crit` header.
    pub critical: Option<RefOrValue<String>>,
    pub compress: bool,
    pub output: String,
}

fn duration(reader: &ElementReader, child: &str) -> Result<Option<Duration>, ConfigError> {
    let Some(text) = reader.text(child) else {
        return Ok(None);
    };
    let problem = "is not a duration such as 30s or 1h (InvalidTimeFormat)";
    parse_duration(text)
        .map(Some)
        .ok_or_else(|| reader.error(child, problem))
}

fn keys(reader: &ElementReader, mode: &Mode) -> Result<Keys, ConfigError> {
    Ok(match mode {
        Mode::Signed(algorithms) => {
            let element = reader.child("SecretKey").or(reader.child("PrivateKey"));
            Keys::Signed {
                key: KeyConfig::read(reader, algorithms, true)?,
                id: match element {
                    Some(key) => RefOrValue::read(&key, "Id")?,
                    None => None,
                },
            }
        }
        Mode::Encrypted(e) => Keys::Encrypted(JweKeyConfig::read(reader, &e.key, true)?),
        Mode::Conflicting => Keys::None,
    })
}

/// `<Compress>`, which Apigee allows on an encrypted JWT only.
fn compress(reader: &ElementReader, mode: &Mode) -> Result<bool, ConfigError> {
    let compress = reader.bool("Compress", false)?;
    match compress && matches!(mode, Mode::Signed(_)) {
        true => Err(reader.error("Compress", "is valid only for an encrypted JWT")),
        false => Ok(compress),
    }
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let mode = Mode::read(def, true)?;
    let mut registered = Vec::new();
    for (claim, element) in [("iss", "Issuer"), ("sub", "Subject"), ("aud", "Audience")] {
        registered.extend(RefOrValue::read(&reader, element)?.map(|value| (claim, value)));
    }
    let id = match reader.child("Id") {
        Some(_) => Some(RefOrValue::read(&reader, "Id")?.filter(|_| reader.text("Id").is_some())),
        None => None,
    };
    let default_output = format!("jwt.{}.generated_jwt", def.name);
    Ok(Arc::new(GenerateJwt {
        name: def.name.clone(),
        keys: keys(&reader, &mode)?,
        compress: compress(&reader, &mode)?,
        mode,
        registered,
        id,
        expires_in: duration(&reader, "ExpiresIn")?,
        not_before: duration(&reader, "NotBefore")?,
        claims: claims::read(&reader, Container::Claims)?,
        headers: claims::read(&reader, Container::Headers)?,
        critical: RefOrValue::read(&reader, "CriticalHeaders")?,
        output: reader
            .text("OutputVariable")
            .unwrap_or(&default_output)
            .to_string(),
    }))
}

impl GenerateJwt {
    async fn sign(
        &self,
        ctx: &MessageContext,
        key: &KeyConfig,
        id: &Option<RefOrValue<String>>,
        algorithm: &str,
    ) -> Result<String, Refusal> {
        let now = ctx
            .services()
            .map_err(|f| refuse(faults::GENERATION_FAILED, f.message))?
            .clock
            .now();
        let resolved = key.resolve(ctx, algorithm).await?;
        let kid = id.as_ref().and_then(|id| id.resolve(ctx));
        let header = self.header(ctx, json!({"alg": algorithm, "typ": "JWT"}), kid);
        let claims = self.claims(ctx, epoch_seconds(now));
        JwtCodec::sign(&header, &claims, &resolved).map_err(|error| match (error, key) {
            (JwtError::InvalidKey(e), KeyConfig::Secret { .. }) => {
                refuse(faults::INVALID_SECRET_KEY, e)
            }
            (JwtError::InvalidKey(e), _) => refuse(faults::INVALID_PRIVATE_KEY, e),
            (other, _) => refuse(faults::GENERATION_FAILED, format!("{other:?}")),
        })
    }

    async fn encrypt(
        &self,
        ctx: &MessageContext,
        keys: &JweKeyConfig,
        algorithm: &str,
        content: &str,
    ) -> Result<String, Refusal> {
        let now = ctx
            .services()
            .map_err(|f| refuse(faults::ENCRYPTION_FAILED, f.message))?
            .clock
            .now();
        let (key, kid) = keys.resolve(ctx).await?;
        let mut base = json!({"enc": content, "typ": "JWT"});
        if self.compress {
            base["zip"] = json!("DEF");
        }
        let header = self.header(ctx, base, kid);
        let claims = self.claims(ctx, epoch_seconds(now));
        jwe::encrypt(&header, &claims, algorithm, &key).map_err(|e| jwe_faults::refusal(e, keys))
    }

    async fn generate(&self, ctx: &MessageContext) -> Result<String, Refusal> {
        match (&self.mode, &self.keys) {
            (Mode::Signed(algorithms), Keys::Signed { key, id }) => {
                self.sign(ctx, key, id, &algorithms[0]).await
            }
            (Mode::Encrypted(e), Keys::Encrypted(keys)) => {
                self.encrypt(ctx, keys, &e.key, e.content.as_deref().unwrap_or_default())
                    .await
            }
            _ => Err(refuse(
                faults::INVALID_CONFIGURATION,
                "both <Algorithm> and <Algorithms>",
            )),
        }
    }
}

#[async_trait]
impl Policy for GenerateJwt {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        match self.generate(ctx).await {
            Ok(token) => {
                ctx.set_named(&self.output, token);
                Ok(())
            }
            Err(refusal) => Err(fail(ctx, &self.name, refusal)),
        }
    }
}
