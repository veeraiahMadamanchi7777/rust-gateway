//! An environment's target server: the runtime balances target endpoints
//! over them and ServiceCallout balances its calls over them.

use crate::SslInfo;
use gw_core::ports::{EntityKey, EntityKind, Scope};
use gw_core::Services;
use serde_json::Value;
use std::sync::Arc;

/// Apigee's target server resource: `name`, `host`, `port`, `isEnabled`,
/// `protocol`, `sSLInfo`.
#[derive(Clone)]
pub struct TargetServer {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub enabled: bool,
    pub protocol: String,
    /// From `sSLInfo.enabled`.
    pub tls: bool,
    /// The whole `sSLInfo`, when the record has one. It then takes
    /// precedence over the target endpoint's `<SSLInfo>`.
    pub ssl: Option<Arc<SslInfo>>,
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

impl TargetServer {
    pub fn from_json(body: &Value) -> Result<Self, String> {
        let text = |field: &str| body.get(field).and_then(Value::as_str).map(str::to_string);
        let info = body.get("sSLInfo").filter(|ssl| ssl.is_object());
        let tls = flag(info.and_then(|ssl| ssl.get("enabled")), false);
        let ssl = info.map(SslInfo::from_json).transpose()?.map(Arc::new);
        Ok(TargetServer {
            name: text("name").ok_or("target server has no `name`")?,
            host: text("host").ok_or("target server has no `host`")?,
            port: port(body.get("port")).unwrap_or(if tls { 443 } else { 80 }),
            enabled: flag(body.get("isEnabled"), true),
            protocol: text("protocol").unwrap_or_else(|| "HTTP".to_string()),
            tls,
            ssl,
        })
    }

    pub fn scheme(&self) -> &'static str {
        if self.tls {
            "https"
        } else {
            "http"
        }
    }

    /// `scheme://host:port`, with no path.
    pub fn base_url(&self) -> String {
        format!("{}://{}:{}", self.scheme(), self.host, self.port)
    }

    /// The target server `name` of the services' environment.
    pub async fn load(services: &Services, name: &str) -> Result<Self, String> {
        let scope = Scope::Environment(services.environment.clone());
        let org = &services.organization;
        let key = EntityKey::new(org, scope, EntityKind::TargetServer, name);
        let record = services.entities.get(&key).await;
        let record = record.map_err(|e| format!("target server `{name}`: {e}"))?;
        let record = record.ok_or_else(|| format!("target server `{name}` is not defined"))?;
        TargetServer::from_json(&record.body)
    }
}
