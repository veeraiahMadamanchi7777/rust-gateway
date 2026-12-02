use crate::error::DeployError;
use gw_core::ports::{EntityKind, EntityStore, Scope};
pub use gw_domain::TargetServer;
use std::collections::BTreeMap;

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
