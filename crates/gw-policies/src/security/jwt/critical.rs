//! The `crit` header: the names GenerateJWT's `<CriticalHeaders>` lists,
//! and VerifyJWT's check that each is in `<KnownHeaders>` unless
//! `<IgnoreCriticalHeaders>` is true.
//! Apigee: reference/policies/generate-jwt-policy, verify-jwt-policy.

use super::faults::{self, refuse, Refusal};
use gw_core::{ConfigError, Variables};
use gw_kit::{DecodedJwt, ElementReader, RefOrValue};
use serde_json::Value;

/// The comma-separated names of a list element, literal or referenced.
pub fn names(list: &Option<RefOrValue<String>>, vars: &dyn Variables) -> Vec<String> {
    let text = list
        .as_ref()
        .and_then(|l| l.resolve(vars))
        .unwrap_or_default();
    let names = text.split(',').map(str::trim).filter(|n| !n.is_empty());
    names.map(str::to_string).collect()
}

pub struct KnownHeaders {
    known: Option<RefOrValue<String>>,
    ignore: bool,
}

impl KnownHeaders {
    pub fn read(reader: &ElementReader) -> Result<KnownHeaders, ConfigError> {
        Ok(KnownHeaders {
            known: RefOrValue::read(reader, "KnownHeaders")?,
            ignore: reader.bool("IgnoreCriticalHeaders", false)?,
        })
    }

    pub fn check(&self, jwt: &DecodedJwt, vars: &dyn Variables) -> Result<(), Refusal> {
        let Some(crit) = jwt.header.get("crit").filter(|_| !self.ignore) else {
            return Ok(());
        };
        let known = names(&self.known, vars);
        let listed = match crit {
            Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
            Value::String(one) => vec![one.as_str()],
            _ => Vec::new(),
        };
        match listed.into_iter().find(|n| !known.iter().any(|k| k == n)) {
            Some(unknown) => Err(refuse(faults::UNHANDLED_CRITICAL_HEADER, unknown)),
            None => Ok(()),
        }
    }
}
