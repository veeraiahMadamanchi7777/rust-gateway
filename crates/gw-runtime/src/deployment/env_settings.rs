//! What an environment's own record says about how its proxies run:
//! the `properties` of Apigee's `Environment` resource
//! (`{"properties": {"property": [{"name", "value"}]}}`).

use crate::error::DeployError;
use gw_core::ports::{EntityKey, EntityKind, EntityStore, Scope};
use serde_json::Value;

/// `features.SSLInfo.Enforce`: when set, it overrides the `Enforce` of
/// every `<SSLInfo>` and target server `sSLInfo` in the environment.
pub async fn ssl_enforce(
    store: &dyn EntityStore,
    org: &str,
    env: &str,
) -> Result<Option<bool>, DeployError> {
    let key = EntityKey::new(org, Scope::Organization, EntityKind::Environment, env);
    let record = store.get(&key).await;
    let record = record.map_err(|e| DeployError::Store(e.to_string()))?;
    Ok(record.and_then(|r| property(&r.body, "features.SSLInfo.Enforce")))
}

fn property(body: &Value, name: &str) -> Option<bool> {
    let list = body.pointer("/properties/property")?.as_array()?;
    let found = list
        .iter()
        .find(|p| p.get("name") == Some(&Value::from(name)))?;
    match found.get("value")? {
        Value::Bool(flag) => Some(*flag),
        Value::String(text) => Some(text.trim().eq_ignore_ascii_case("true")),
        _ => None,
    }
}
