//! Key value maps live at three scopes; the path says which. The record
//! is the one the KeyValueMapOperations policy reads:
//! `{"name", "encrypted", "entry": [{"name", "value", "values"}]}`.

use crate::error::{ApiError, ApiResult};
use crate::path::check_org;
use crate::state::MgmtState;
use gw_core::ports::{EntityKey, EntityKind, Scope};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub type Params = HashMap<String, String>;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    pub name: String,
    pub value: String,
    /// The policy's form: one item per value, so a value may hold commas.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
}

impl Entry {
    pub fn new(name: &str, value: &str) -> Self {
        Entry {
            name: name.into(),
            value: value.into(),
            values: vec![value.into()],
        }
    }

    /// The entry as the management API shows it.
    pub fn shown(&self) -> serde_json::Value {
        serde_json::json!({ "name": self.name, "value": self.value })
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Map {
    pub name: String,
    pub encrypted: bool,
    pub entry: Vec<Entry>,
}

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
