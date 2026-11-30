//! GenerateJWT: builds a signed JWT from configured claims and writes it
//! to a flow variable.

use super::claims::{self, render, ClaimSpec, Container};
use super::faults::{self, fail, refuse, Refusal};
use super::keys::KeyConfig;
use super::time::{epoch_seconds, parse_duration};
use super::verify::algorithms;
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Variables};
use gw_kit::{ElementReader, JwtCodec, JwtError, RefOrValue};
use serde_json::{json, Map, Value};
use std::sync::Arc;
use std::time::Duration;

struct GenerateJwt {
    name: String,
    algorithm: String,
    key: KeyConfig,
    key_id: Option<RefOrValue<String>>,
    /// `iss`, `sub` and `aud`, when configured.
    registered: Vec<(&'static str, RefOrValue<String>)>,
    /// `<Id>`: a value, or empty for a generated UUID.
    id: Option<Option<RefOrValue<String>>>,
    expires_in: Option<Duration>,
    not_before: Option<Duration>,
    claims: Vec<ClaimSpec>,
    headers: Vec<ClaimSpec>,
    output: String,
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

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let algorithms = algorithms(&reader)?;
    let key_element = reader.child("SecretKey").or(reader.child("PrivateKey"));
    let mut registered = Vec::new();
    for (claim, element) in [("iss", "Issuer"), ("sub", "Subject"), ("aud", "Audience")] {
        registered.extend(RefOrValue::read(&reader, element)?.map(|value| (claim, value)));
    }
    let default_output = format!("jwt.{}.generated_jwt", def.name);
    Ok(Arc::new(GenerateJwt {
        name: def.name.clone(),
        key: KeyConfig::read(&reader, &algorithms, true)?,
        algorithm: algorithms[0].clone(),
        key_id: match key_element {
            Some(key) => RefOrValue::read(&key, "Id")?,
            None => None,
        },
        registered,
        id: match reader.child("Id") {
            Some(_) => {
                Some(RefOrValue::read(&reader, "Id")?.filter(|_| reader.text("Id").is_some()))
            }
            None => None,
        },
        expires_in: duration(&reader, "ExpiresIn")?,
        not_before: duration(&reader, "NotBefore")?,
        claims: claims::read(&reader, Container::Claims)?,
        headers: claims::read(&reader, Container::Headers)?,
        output: reader
            .text("OutputVariable")
            .unwrap_or(&default_output)
            .to_string(),
    }))
}

impl GenerateJwt {
    fn header(&self, vars: &dyn Variables) -> Map<String, Value> {
        let mut header = Map::new();
        header.insert("alg".into(), json!(self.algorithm));
        header.insert("typ".into(), json!("JWT"));
        if let Some(kid) = self.key_id.as_ref().and_then(|id| id.resolve(vars)) {
            header.insert("kid".into(), json!(kid));
        }
        for spec in &self.headers {
            header.extend(spec.value(vars).map(|value| (spec.name.clone(), value)));
        }
        header
    }

    fn claims(&self, vars: &dyn Variables, now: i64) -> Map<String, Value> {
        let mut claims = Map::new();
        for (name, value) in &self.registered {
            let Some(text) = value.resolve(vars).map(|text| render(&text, vars)) else {
                continue;
            };
            // Several comma-separated audiences become an array.
            let many: Vec<&str> = text.split(',').map(str::trim).collect();
            let value = if *name == "aud" && many.len() > 1 {
                json!(many)
            } else {
                json!(text)
            };
            claims.insert(name.to_string(), value);
        }
        claims.insert("iat".into(), json!(now));
        let seconds = |d: Duration| now + d.as_secs() as i64;
        claims.extend(
            self.expires_in
                .map(|d| ("exp".to_string(), json!(seconds(d)))),
        );
        claims.extend(
            self.not_before
                .map(|d| ("nbf".to_string(), json!(seconds(d)))),
        );
        if let Some(id) = &self.id {
            let given = id.as_ref().and_then(|id| id.resolve(vars));
            let id = given.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            claims.insert("jti".into(), json!(id));
        }
        for spec in &self.claims {
            claims.extend(spec.value(vars).map(|value| (spec.name.clone(), value)));
        }
        claims
    }

    async fn generate(&self, ctx: &MessageContext) -> Result<String, Refusal> {
        let failed = |reason: String| refuse(faults::GENERATION_FAILED, reason);
        let now = ctx.services().map_err(|f| failed(f.message))?.clock.now();
        let key = self.key.resolve(ctx, &self.algorithm).await?;
        let (header, claims) = (self.header(ctx), self.claims(ctx, epoch_seconds(now)));
        JwtCodec::sign(&header, &claims, &key).map_err(|error| match (error, &self.key) {
            (JwtError::InvalidKey(e), KeyConfig::Secret { .. }) => {
                refuse(faults::INVALID_SECRET_KEY, e)
            }
            (JwtError::InvalidKey(e), _) => refuse(faults::INVALID_PRIVATE_KEY, e),
            (other, _) => failed(format!("{other:?}")),
        })
    }
}

#[async_trait]
impl Policy for GenerateJwt {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        match self.generate(ctx).await {
            Ok(token) => {
                ctx.set(&self.output, token);
                Ok(())
            }
            Err(refusal) => Err(fail(ctx, &self.name, refusal)),
        }
    }
}
