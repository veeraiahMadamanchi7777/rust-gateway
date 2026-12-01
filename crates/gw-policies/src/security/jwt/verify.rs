//! VerifyJWT: checks a signed JWT's signature, or decrypts an encrypted
//! one, then its validity period and claims, and sets the token's
//! contents as flow variables.

use super::claims::{self, Container};
use super::faults::{self, fail, refuse, Refusal};
use super::jwe_keys::JweKeyConfig;
use super::jwe_verify;
use super::keys::KeyConfig;
use super::mode::Mode;
use super::time::parse_duration;
use super::token_source::TokenSource;
use super::vars;
use super::verify_claims::Expectations;
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{DecodedJwt, ElementReader, JwtCodec, JwtError, RefOrValue};
use std::sync::Arc;

enum Keys {
    Signed(KeyConfig),
    Encrypted(JweKeyConfig),
    None,
}

struct VerifyJwt {
    name: String,
    source: TokenSource,
    mode: Mode,
    keys: Keys,
    expectations: Expectations,
}

fn keys(reader: &ElementReader, mode: &Mode) -> Result<Keys, ConfigError> {
    Ok(match mode {
        Mode::Signed(algorithms) => Keys::Signed(KeyConfig::read(reader, algorithms, false)?),
        Mode::Encrypted(e) => Keys::Encrypted(JweKeyConfig::read(reader, &e.key, false)?),
        Mode::Conflicting => Keys::None,
    })
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let mode = Mode::read(def, false)?;
    let allowance = match reader.text("TimeAllowance") {
        Some(text) => parse_duration(text)
            .ok_or_else(|| reader.error("TimeAllowance", "is not a duration such as 30s"))?,
        None => Default::default(),
    };
    Ok(Arc::new(VerifyJwt {
        name: def.name.clone(),
        source: TokenSource::read(&reader)?,
        keys: keys(&reader, &mode)?,
        mode,
        expectations: Expectations {
            issuer: RefOrValue::read(&reader, "Issuer")?,
            subject: RefOrValue::read(&reader, "Subject")?,
            audience: RefOrValue::read(&reader, "Audience")?,
            claims: claims::read(&reader, Container::Claims)?,
            headers: claims::read(&reader, Container::Headers)?,
            time_allowance: allowance,
        },
    }))
}

/// Why a signature check failed, in the policy's fault vocabulary.
fn signature_refusal(jwt: &DecodedJwt, error: JwtError, key: &KeyConfig) -> Refusal {
    let kid = jwt.key_id().unwrap_or_default();
    match (error, key) {
        (JwtError::SignatureMismatch, _) => refuse(faults::INVALID_TOKEN, "signature mismatch"),
        (JwtError::NoMatchingKey, _) if kid.is_empty() => refuse(faults::KEY_ID_MISSING, ""),
        (JwtError::NoMatchingKey, _) => refuse(faults::NO_MATCHING_PUBLIC_KEY, kid),
        (JwtError::InvalidKey(e), KeyConfig::Secret { .. }) => {
            refuse(faults::INVALID_SECRET_KEY, e)
        }
        (JwtError::InvalidKey(e), _) => refuse(faults::KEY_PARSING_FAILED, e),
        (other, _) => refuse(faults::INVALID_TOKEN, format!("{other:?}")),
    }
}

async fn signed(
    ctx: &MessageContext,
    token: &str,
    algorithms: &[String],
    key: &KeyConfig,
) -> Result<DecodedJwt, Refusal> {
    let jwt =
        JwtCodec::decode(token).map_err(|e| refuse(faults::FAILED_TO_DECODE, format!("{e:?}")))?;
    let algorithm = jwt.algorithm();
    if algorithm.is_empty() {
        return Err(refuse(faults::NO_ALGORITHM_IN_HEADER, ""));
    }
    if !algorithms.iter().any(|allowed| allowed == algorithm) {
        return Err(refuse(faults::ALGORITHM_MISMATCH, algorithm));
    }
    let resolved = key.resolve(ctx, algorithm).await?;
    JwtCodec::verify(&jwt, &resolved).map_err(|e| signature_refusal(&jwt, e, key))?;
    Ok(jwt)
}

impl VerifyJwt {
    async fn verify(&self, ctx: &MessageContext) -> Result<DecodedJwt, Refusal> {
        let services = ctx
            .services()
            .map_err(|f| refuse(faults::INVALID_TOKEN, f.message))?;
        let now = services.clock.now();
        let token = self.source.token(ctx)?;
        let jwt = match (&self.mode, &self.keys) {
            (Mode::Signed(algorithms), Keys::Signed(key)) => {
                signed(ctx, &token, algorithms, key).await?
            }
            (Mode::Encrypted(expected), Keys::Encrypted(keys)) => {
                jwe_verify::decrypt(ctx, &token, expected, keys).await?
            }
            _ => {
                return Err(refuse(
                    faults::INVALID_CONFIGURATION,
                    "both <Algorithm> and <Algorithms>",
                ))
            }
        };
        self.expectations.check(&jwt, ctx, now)?;
        Ok(jwt)
    }
}

#[async_trait]
impl Policy for VerifyJwt {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let now = ctx.services()?.clock.now();
        match self.verify(ctx).await {
            Ok(jwt) => {
                vars::set_decoded(ctx, &self.name, &jwt, now);
                ctx.set(&format!("jwt.{}.valid", self.name), true);
                Ok(())
            }
            Err(refusal) => {
                ctx.set(&format!("jwt.{}.valid", self.name), false);
                Err(fail(ctx, &self.name, refusal))
            }
        }
    }
}
