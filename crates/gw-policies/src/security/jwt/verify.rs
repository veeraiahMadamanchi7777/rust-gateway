//! VerifyJWT: checks a signed JWT's signature, validity period and
//! claims, and sets the token's contents as flow variables.

use super::claims::{self, Container};
use super::faults::{self, fail, refuse, Refusal};
use super::keys::{KeyConfig, ALGORITHMS};
use super::time::parse_duration;
use super::token_source::TokenSource;
use super::vars;
use super::verify_claims::Expectations;
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{DecodedJwt, ElementReader, JwtCodec, JwtError, RefOrValue};
use std::sync::Arc;

struct VerifyJwt {
    name: String,
    source: TokenSource,
    algorithms: Vec<String>,
    key: KeyConfig,
    expectations: Expectations,
}

/// `<Algorithm>`: one name or a comma-separated list, all supported.
pub fn algorithms(reader: &ElementReader) -> Result<Vec<String>, ConfigError> {
    let text = reader.text("Algorithm");
    let text =
        text.ok_or_else(|| reader.error("Algorithm", "is required (MissingConfigurationElement)"))?;
    let names: Vec<String> = text.split(',').map(|a| a.trim().to_string()).collect();
    match names.iter().all(|name| ALGORITHMS.contains(&name.as_str())) {
        true => Ok(names),
        false => Err(reader.error(
            "Algorithm",
            "is not a supported algorithm (InvalidValueForElement)",
        )),
    }
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let algorithms = algorithms(&reader)?;
    let allowance = match reader.text("TimeAllowance") {
        Some(text) => parse_duration(text)
            .ok_or_else(|| reader.error("TimeAllowance", "is not a duration such as 30s"))?,
        None => Default::default(),
    };
    Ok(Arc::new(VerifyJwt {
        name: def.name.clone(),
        source: TokenSource::read(&reader)?,
        key: KeyConfig::read(&reader, &algorithms, false)?,
        algorithms,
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

impl VerifyJwt {
    /// Why a signature check failed, in the policy's fault vocabulary.
    fn signature_refusal(&self, jwt: &DecodedJwt, error: JwtError) -> Refusal {
        let kid = jwt.key_id().unwrap_or_default();
        match (error, &self.key) {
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

    async fn verify(&self, ctx: &MessageContext) -> Result<DecodedJwt, Refusal> {
        let now = ctx
            .services()
            .map_err(|f| refuse(faults::INVALID_TOKEN, f.message))?
            .clock
            .now();
        let token = self.source.token(ctx)?;
        let jwt = JwtCodec::decode(&token)
            .map_err(|e| refuse(faults::FAILED_TO_DECODE, format!("{e:?}")))?;
        let algorithm = jwt.algorithm();
        if algorithm.is_empty() {
            return Err(refuse(faults::NO_ALGORITHM_IN_HEADER, ""));
        }
        if !self.algorithms.iter().any(|allowed| allowed == algorithm) {
            return Err(refuse(faults::ALGORITHM_MISMATCH, algorithm));
        }
        let key = self.key.resolve(ctx, algorithm).await?;
        JwtCodec::verify(&jwt, &key).map_err(|e| self.signature_refusal(&jwt, e))?;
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
