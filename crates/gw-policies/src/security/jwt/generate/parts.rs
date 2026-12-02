//! The header and the claims GenerateJWT puts in a token, signed or
//! encrypted alike.

use super::super::claims::render;
use super::super::critical::names;
use super::GenerateJwt;
use gw_core::Variables;
use serde_json::{json, Map, Value};
use std::time::Duration;

impl GenerateJwt {
    /// `base` (`alg` and `typ`, or `enc`, `typ` and `zip`), the key id,
    /// `<AdditionalHeaders>` and `crit` from `<CriticalHeaders>`.
    pub(super) fn header(
        &self,
        vars: &dyn Variables,
        base: Value,
        kid: Option<String>,
    ) -> Map<String, Value> {
        let mut header = match base {
            Value::Object(map) => map,
            _ => Map::new(),
        };
        if let Some(kid) = kid {
            header.insert("kid".into(), json!(kid));
        }
        for spec in &self.headers {
            header.extend(spec.value(vars).map(|value| (spec.name.clone(), value)));
        }
        let critical = names(&self.critical, vars);
        if !critical.is_empty() {
            header.insert("crit".into(), json!(critical));
        }
        header
    }

    fn registered_claims(&self, vars: &dyn Variables, claims: &mut Map<String, Value>) {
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
    }

    pub(super) fn claims(&self, vars: &dyn Variables, now: i64) -> Map<String, Value> {
        let mut claims = Map::new();
        self.registered_claims(vars, &mut claims);
        claims.insert("iat".into(), json!(now));
        let seconds = |d: Duration| json!(now + d.as_secs() as i64);
        claims.extend(self.expires_in.map(|d| ("exp".to_string(), seconds(d))));
        claims.extend(self.not_before.map(|d| ("nbf".to_string(), seconds(d))));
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
}
