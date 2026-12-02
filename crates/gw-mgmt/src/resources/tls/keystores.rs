//! `environments/{env}/keystores`: keystores and truststores. Each is one
//! `EntityKind::Keystore` record in the environment, holding its aliases
//! whole (`gw_domain::entities::Keystore`), which the runtime reads. The API
//! shows Apigee's `Keystore`: the name and the alias names.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, env};
use crate::records::{self, Versioned};
use crate::resources::environments;
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::env_key;
use gw_core::ports::{EntityKey, EntityKind, Scope};
use gw_domain::entities::Keystore;
use serde::Deserialize;
use serde_json::{json, Value};

/// Whether every character is a word character, whitespace, `.` or `-`,
/// and there are 1 to 255 of them: `[\w[:space:].-]{1,255}`.
pub fn valid_name(name: &str) -> bool {
    let allowed =
        |c: char| c.is_alphanumeric() || c == '_' || c.is_whitespace() || ".-".contains(c);
    (1..=255).contains(&name.chars().count()) && name.chars().all(allowed)
}

pub fn record_key(state: &MgmtState, env: &str, name: &str) -> EntityKey {
    env_key(&state.organization, env, EntityKind::Keystore, name)
}

/// The keystore as stored, or 404.
pub async fn load(state: &MgmtState, env: &str, name: &str) -> ApiResult<Versioned<Keystore>> {
    let found = records::find(state.entities.as_ref(), &record_key(state, env, name)).await?;
    found.ok_or_else(|| ApiError::not_found(format!("keystore {name}")))
}

/// Apigee's `Keystore`: the name and the names of its aliases.
pub fn shown(keystore: &Keystore) -> Value {
    let aliases: Vec<&str> = keystore.aliases.iter().map(|a| a.alias.as_str()).collect();
    json!({"name": keystore.name, "aliases": aliases})
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CreateQuery {
    name: Option<String>,
}

async fn create(
    State(s): State<MgmtState>,
    Path((o, e)): Path<(String, String)>,
    Query(query): Query<CreateQuery>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    environments::require(&s, &e).await?;
    let name = query
        .name
        .or_else(|| body["name"].as_str().map(str::to_string));
    let name = name.unwrap_or_default();
    if !valid_name(&name) {
        let message = format!("keystore name `{name}` must match [\\w[:space:].-]{{1,255}}");
        return Err(ApiError::invalid(message));
    }
    let keystore = Keystore {
        name: name.clone(),
        aliases: Vec::new(),
    };
    records::create(s.entities.as_ref(), &record_key(&s, &e, &name), &keystore).await?;
    Ok(Json(shown(&keystore)))
}

async fn list(
    State(s): State<MgmtState>,
    Path((o, e)): Path<(String, String)>,
) -> ApiResult<Json<Vec<String>>> {
    check_org(&s, &o)?;
    environments::require(&s, &e).await?;
    let scope = Scope::Environment(e);
    let all: Vec<Keystore> =
        records::list(s.entities.as_ref(), &o, &scope, EntityKind::Keystore).await?;
    Ok(Json(all.into_iter().map(|k| k.name).collect()))
}

type One = Path<(String, String, String)>;

async fn one(State(s): State<MgmtState>, Path((o, e, n)): One) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    Ok(Json(shown(&load(&s, &e, &n).await?.body)))
}

async fn delete(State(s): State<MgmtState>, Path((o, e, n)): One) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let found = load(&s, &e, &n).await?;
    records::delete(s.entities.as_ref(), &record_key(&s, &e, &n)).await?;
    Ok(Json(shown(&found.body)))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&env("/keystores"), get(list).post(create))
        .route(&env("/keystores/{keystore}"), get(one).delete(delete))
}
