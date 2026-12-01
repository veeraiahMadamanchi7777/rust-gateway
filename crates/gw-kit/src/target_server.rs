//! An environment's target server, read from the entity store by a
//! policy that balances over named servers (ServiceCallout).

use gw_core::ports::{EntityKey, EntityKind, Scope};
use gw_core::Services;
use serde_json::Value;

/// Apigee's target server resource: `name`, `host`, `port`, `isEnabled`
/// and `sSLInfo.enabled`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetServerRecord {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub enabled: bool,
    pub tls: bool,
    /// The record's `sSLInfo` as written, for [`crate::SslInfo::from_json`].
    pub ssl: Option<Value>,
}

/// Apigee tooling writes booleans and numbers both bare and as strings.
fn flag(value: Option<&Value>, default: bool) -> bool {
    match value {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s.eq_ignore_ascii_case("true"),
        _ => default,
    }
}

fn port(value: Option<&Value>) -> Option<u16> {
    match value? {
        Value::Number(n) => u16::try_from(n.as_u64()?).ok(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

impl TargetServerRecord {
    pub fn from_json(body: &Value) -> Result<Self, String> {
        let text = |field: &str| body.get(field).and_then(Value::as_str).map(str::to_string);
        let ssl = body.get("sSLInfo").and_then(|ssl| ssl.get("enabled"));
        let tls = flag(ssl, false);
        Ok(TargetServerRecord {
            name: text("name").ok_or("target server has no `name`")?,
            host: text("host").ok_or("target server has no `host`")?,
            port: port(body.get("port")).unwrap_or(if tls { 443 } else { 80 }),
            enabled: flag(body.get("isEnabled"), true),
            tls,
            ssl: body.get("sSLInfo").cloned(),
        })
    }

    /// `scheme://host:port`, with no path.
    pub fn base_url(&self) -> String {
        let scheme = if self.tls { "https" } else { "http" };
        format!("{scheme}://{}:{}", self.host, self.port)
    }

    /// The target server `name` of the services' environment.
    pub async fn load(services: &Services, name: &str) -> Result<Self, String> {
        let scope = Scope::Environment(services.environment.clone());
        let org = &services.organization;
        let key = EntityKey::new(org, scope, EntityKind::TargetServer, name);
        let record = services.entities.get(&key).await;
        let record = record.map_err(|e| format!("target server `{name}`: {e}"))?;
        let record = record.ok_or_else(|| format!("target server `{name}` is not defined"))?;
        TargetServerRecord::from_json(&record.body)
    }
}
