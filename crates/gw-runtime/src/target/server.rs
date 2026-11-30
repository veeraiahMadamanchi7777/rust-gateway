use super::ssl_info::SslInfo;
use crate::error::DeployError;
use gw_core::ports::{EntityKind, EntityStore, Scope};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A named backend server of an environment, as in Apigee's target server
/// resource: `name`, `host`, `port`, `isEnabled`, `protocol`, `sSLInfo`.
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
    pub fn from_json(body: &Value) -> Result<TargetServer, String> {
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
}

/// The target servers of one environment, by name. A record that cannot
/// be read is left out, so only a proxy that names it fails to deploy.
pub async fn load_servers(
    store: &dyn EntityStore,
    org: &str,
    env: &str,
) -> Result<BTreeMap<String, TargetServer>, DeployError> {
    let scope = Scope::Environment(env.to_string());
    let records = store.list(org, &scope, EntityKind::TargetServer).await;
    let records = records.map_err(|e| DeployError::Store(e.to_string()))?;
    let servers = records
        .iter()
        .filter_map(|r| TargetServer::from_json(&r.body).ok());
    Ok(servers.map(|s| (s.name.clone(), s)).collect())
}
