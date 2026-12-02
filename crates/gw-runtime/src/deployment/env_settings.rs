//! What an environment's own record says about how its proxies run:
//! the `properties` of Apigee's `Environment` resource
//! (`{"properties": {"property": [{"name", "value"}]}}`).

use crate::error::DeployError;
use gw_core::ports::{EntityKind, EntityStore};
use gw_domain::entities::load_from;
use gw_domain::records::Environment;

/// `features.SSLInfo.Enforce`: when set, it overrides the `Enforce` of
/// every `<SSLInfo>` and target server `sSLInfo` in the environment.
pub async fn ssl_enforce(
    store: &dyn EntityStore,
    org: &str,
    env: &str,
) -> Result<Option<bool>, DeployError> {
    let record = load_from::<Environment>(store, org, EntityKind::Environment, env).await;
    let record = record.map_err(|e| DeployError::Store(e.to_string()))?;
    Ok(record.and_then(|r| r.flag("features.SSLInfo.Enforce")))
}
