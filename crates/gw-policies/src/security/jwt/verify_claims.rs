//! The checks VerifyJWT makes on a token's claims once its signature is
//! known to be good.

use super::claims::{render, ClaimSpec};
use super::critical::KnownHeaders;
use super::faults::{self, refuse, Refusal};
use super::lifetime::Lifetime;
use super::vars::text;
use gw_core::Variables;
use gw_kit::{DecodedJwt, RefOrValue};
use serde_json::Value;
use std::time::SystemTime;

/// What the policy requires of the claims.
pub struct Expectations {
    pub issuer: Option<RefOrValue<String>>,
    pub subject: Option<RefOrValue<String>>,
    pub audience: Option<RefOrValue<String>>,
    pub claims: Vec<ClaimSpec>,
    pub headers: Vec<ClaimSpec>,
    pub lifetime: Lifetime,
    pub known_headers: KnownHeaders,
}

fn expected(value: &Option<RefOrValue<String>>, vars: &dyn Variables) -> Option<String> {
    let text = value.as_ref()?.resolve(vars)?;
    Some(render(&text, vars)).filter(|t| !t.is_empty())
}

/// The token's audiences: `aud` may be one string or an array.
fn audiences(jwt: &DecodedJwt) -> Vec<String> {
    match jwt.claims.get("aud") {
        Some(Value::Array(items)) => items.iter().map(text).collect(),
        Some(value) => vec![text(value)],
        None => Vec::new(),
    }
}

impl Expectations {
    pub fn check(
        &self,
        jwt: &DecodedJwt,
        vars: &dyn Variables,
        now: SystemTime,
    ) -> Result<(), Refusal> {
        self.lifetime.check(jwt, vars, now)?;
        self.known_headers.check(jwt, vars)?;
        let claim = |name: &str| jwt.claims.get(name).map(text);
        if let Some(issuer) = expected(&self.issuer, vars) {
            if claim("iss").as_deref() != Some(issuer.as_str()) {
                return Err(refuse(faults::ISSUER_MISMATCH, issuer));
            }
        }
        if let Some(subject) = expected(&self.subject, vars) {
            if claim("sub").as_deref() != Some(subject.as_str()) {
                return Err(refuse(faults::SUBJECT_MISMATCH, subject));
            }
        }
        if let Some(audience) = expected(&self.audience, vars) {
            let present = audiences(jwt);
            let mut wanted = audience.split(',').map(str::trim);
            if !wanted.any(|a| present.iter().any(|p| p == a)) {
                return Err(refuse(faults::AUDIENCE_MISMATCH, audience));
            }
        }
        let groups = [(&self.claims, &jwt.claims), (&self.headers, &jwt.header)];
        for (specs, actual) in groups {
            for spec in specs {
                // Compared as text, so "3" and 3 are the same claim value.
                let wanted = spec.value(vars).as_ref().map(text);
                if wanted.is_none() || actual.get(&spec.name).map(text) != wanted {
                    return Err(refuse(faults::INVALID_CLAIM, &spec.name));
                }
            }
        }
        Ok(())
    }
}
