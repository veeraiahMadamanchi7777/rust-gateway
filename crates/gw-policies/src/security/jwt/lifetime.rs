//! VerifyJWT's time checks: `exp` and `nbf` with `<TimeAllowance>`, a
//! future `iat` unless `<IgnoreIssuedAt>`, and `<MaxLifespan>`.
//! Apigee: reference/policies/verify-jwt-policy.

use super::faults::{self, refuse, Refusal};
use super::time::{epoch_seconds, parse_duration};
use gw_core::{ConfigError, Variables};
use gw_kit::{DecodedJwt, ElementReader, RefOrValue};
use serde_json::Value;
use std::time::SystemTime;

struct MaxLifespan {
    limit: RefOrValue<String>,
    /// Count from `iat` rather than `nbf`.
    use_issue_time: bool,
}

pub struct Lifetime {
    allowance: Option<RefOrValue<String>>,
    ignore_issued_at: bool,
    max_lifespan: Option<MaxLifespan>,
}

/// A literal duration is checked at deployment; a referenced one when used.
fn duration_element(
    reader: &ElementReader,
    name: &str,
) -> Result<Option<RefOrValue<String>>, ConfigError> {
    let value: Option<RefOrValue<String>> = RefOrValue::read(reader, name)?;
    let literal = value.as_ref().and_then(RefOrValue::literal_value);
    if literal.is_some_and(|text| parse_duration(text).is_none()) {
        return Err(reader.error(name, "is not a duration such as 30s"));
    }
    Ok(value)
}

/// The duration in seconds; an unparsable referenced value is refused.
fn seconds(value: &RefOrValue<String>, vars: &dyn Variables) -> Result<Option<i64>, Refusal> {
    let Some(text) = value.resolve(vars) else {
        return Ok(None);
    };
    let parsed = parse_duration(&text).map(|d| d.as_secs() as i64);
    parsed
        .map(Some)
        .ok_or_else(|| refuse(faults::INVALID_CONFIGURATION, format!("duration {text}")))
}

impl Lifetime {
    pub fn read(reader: &ElementReader) -> Result<Lifetime, ConfigError> {
        let max_lifespan = duration_element(reader, "MaxLifespan")?.map(|limit| MaxLifespan {
            limit,
            use_issue_time: reader
                .child("MaxLifespan")
                .and_then(|c| c.attr("useIssueTime"))
                .is_some_and(|v| v.trim().eq_ignore_ascii_case("true")),
        });
        Ok(Lifetime {
            allowance: duration_element(reader, "TimeAllowance")?,
            ignore_issued_at: reader.bool("IgnoreIssuedAt", false)?,
            max_lifespan,
        })
    }

    pub fn check(
        &self,
        jwt: &DecodedJwt,
        vars: &dyn Variables,
        now: SystemTime,
    ) -> Result<(), Refusal> {
        let now = epoch_seconds(now);
        let allowance = match &self.allowance {
            Some(value) => seconds(value, vars)?.unwrap_or(0),
            None => 0,
        };
        let time = |name: &str| jwt.claims.get(name).and_then(Value::as_i64);
        if time("exp").is_some_and(|expiry| expiry + allowance <= now) {
            return Err(refuse(faults::TOKEN_EXPIRED, "policy clock is past exp"));
        }
        let early = |name: &str| time(name).is_some_and(|t| t - allowance > now);
        if early("nbf") {
            return Err(refuse(
                faults::TOKEN_NOT_YET_VALID,
                "policy clock is before nbf",
            ));
        }
        if !self.ignore_issued_at && early("iat") {
            return Err(refuse(
                faults::TOKEN_NOT_YET_VALID,
                "policy clock is before iat",
            ));
        }
        self.check_lifespan(vars, time("exp"), time("nbf"), time("iat"))
    }

    fn check_lifespan(
        &self,
        vars: &dyn Variables,
        exp: Option<i64>,
        nbf: Option<i64>,
        iat: Option<i64>,
    ) -> Result<(), Refusal> {
        let Some(max) = &self.max_lifespan else {
            return Ok(());
        };
        let Some(limit) = seconds(&max.limit, vars)? else {
            return Ok(());
        };
        let (start, claim) = match max.use_issue_time {
            true => (iat, "iat"),
            false => (nbf, "nbf"),
        };
        let (Some(exp), Some(start)) = (exp, start) else {
            return Err(refuse(
                faults::INVALID_TOKEN,
                format!("MaxLifespan needs exp and {claim}"),
            ));
        };
        if exp - start > limit {
            return Err(refuse(
                faults::INVALID_TOKEN,
                "lifespan exceeds MaxLifespan",
            ));
        }
        Ok(())
    }
}
