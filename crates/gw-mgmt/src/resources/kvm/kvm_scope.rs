//! Key value maps live at three scopes; the path says which. The record
//! is the one the KeyValueMapOperations policy reads
//! (`gw_domain::kvm_record`).

use crate::error::{ApiError, ApiResult};
use crate::path::check_org;
use crate::state::MgmtState;
use gw_core::ports::{EntityKey, EntityKind, Scope};
use std::collections::HashMap;

pub type Params = HashMap<String, String>;

pub use gw_domain::kvm_record::{KvmEntry as Entry, KvmRecord as Map};

/// The scope named by the path parameters, after checking the org.
pub fn scope(state: &MgmtState, params: &Params) -> ApiResult<Scope> {
    check_org(
        state,
        params.get("org").map(String::as_str).unwrap_or_default(),
    )?;
    Ok(match (params.get("env"), params.get("api")) {
        (Some(env), _) => Scope::Environment(env.clone()),
        (_, Some(api)) => Scope::Proxy(api.clone()),
        _ => Scope::Organization,
    })
}

pub fn param<'a>(params: &'a Params, name: &str) -> ApiResult<&'a str> {
    let value = params.get(name).map(String::as_str);
    value.ok_or_else(|| ApiError::invalid(format!("missing path parameter {name}")))
}

pub fn map_key(state: &MgmtState, params: &Params) -> ApiResult<EntityKey> {
    let scope = scope(state, params)?;
    let name = param(params, "map")?;
    Ok(EntityKey::new(
        &state.organization,
        scope,
        EntityKind::KeyValueMap,
        name,
    ))
}

/// The route prefixes of the three scopes.
pub fn prefixes() -> [String; 3] {
    [
        crate::path::org("/keyvaluemaps"),
        crate::path::env("/keyvaluemaps"),
        crate::path::org("/apis/{api}/keyvaluemaps"),
    ]
}
