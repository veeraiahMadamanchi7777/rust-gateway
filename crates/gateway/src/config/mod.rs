//! The gateway's YAML configuration file (see examples/config/gateway.yaml).

mod version_check;

use gw_store::StoreConfig;
use serde::Deserialize;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GatewayConfig {
    pub organization: String,
    pub traffic: Listen,
    pub management: Management,
    /// Where file records and bundle zips are kept; overrides
    /// `store.data_dir` when given.
    #[serde(default)]
    pub data_dir: Option<PathBuf>,
    #[serde(default)]
    pub store: StoreConfig,
    /// Environments created at start-up when they do not exist yet.
    #[serde(default)]
    pub environments: Vec<String>,
    /// Environment groups created at start-up when they do not exist yet.
    #[serde(default)]
    pub env_groups: Vec<EnvGroupConfig>,
    /// Write one access log line per request to standard output.
    #[serde(default)]
    pub access_log: bool,
    /// Write one JSON record per request with the fields Apigee analytics
    /// records (see `gw_runtime::observe::AnalyticsLog`).
    #[serde(default)]
    pub analytics_log: bool,
    /// How often, in seconds, the versions of the records the snapshot
    /// is built from are compared with what the change feed announced,
    /// so a lost announcement is caught. 0 turns the check off.
    #[serde(default = "default_version_check")]
    pub version_check_seconds: u64,
    /// On SIGTERM or SIGINT, how long requests in flight may take to
    /// finish before their connections are closed.
    #[serde(default = "default_grace")]
    pub shutdown_grace_seconds: u64,
    /// The longest time, in seconds, a cached API key, app, developer or
    /// product is used by VerifyAPIKey and VerifyAccessToken (whose own
    /// `CacheExpiryInSeconds` may ask for less). 0 turns the cache off.
    #[serde(default = "default_entity_cache")]
    pub entity_cache_seconds: u64,
}

fn default_entity_cache() -> u64 {
    180
}

fn default_version_check() -> u64 {
    30
}

fn default_grace() -> u64 {
    30
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listen {
    pub listen: SocketAddr,
    #[serde(default)]
    pub tls: Option<Tls>,
}

/// PEM files for a TLS listener.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tls {
    pub cert: PathBuf,
    pub key: PathBuf,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Management {
    pub listen: SocketAddr,
    /// The bearer token the management API requires. `admin_token_env`
    /// names an environment variable to read it from instead.
    #[serde(default)]
    pub admin_token: Option<String>,
    #[serde(default)]
    pub admin_token_env: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnvGroupConfig {
    pub name: String,
    pub hostnames: Vec<String>,
    #[serde(default)]
    pub environments: Vec<String>,
}

impl GatewayConfig {
    pub fn parse(text: &str) -> Result<GatewayConfig, String> {
        let mut config: GatewayConfig = serde_yaml_ng::from_str(text).map_err(|e| e.to_string())?;
        if let Some(dir) = &config.data_dir {
            config.store.data_dir = dir.clone();
        }
        config.admin_token()?;
        Ok(config)
    }

    pub fn load(path: &Path) -> Result<GatewayConfig, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        GatewayConfig::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn admin_token(&self) -> Result<String, String> {
        let management = &self.management;
        let from_env = management.admin_token_env.as_ref().map(std::env::var);
        let token = match from_env {
            Some(Ok(token)) => Some(token),
            Some(Err(_)) => return Err("the admin token environment variable is not set".into()),
            None => management.admin_token.clone(),
        };
        match token.filter(|t| !t.trim().is_empty()) {
            Some(token) => Ok(token),
            None => Err("management.admin_token (or admin_token_env) is required".into()),
        }
    }
}
