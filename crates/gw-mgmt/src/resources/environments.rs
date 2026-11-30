//! `environments`: create, list, get and delete environments.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, org};
use crate::records;
use crate::state::MgmtState;
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::{now_millis, org_key, Environment};
use gw_core::ports::{EntityKind, Scope};

/// The environment must exist before anything is put in it.
pub async fn require(state: &MgmtState, env: &str) -> ApiResult<Environment> {
    let key = org_key(&state.organization, EntityKind::Environment, env);
    let found = records::find(state.entities.as_ref(), &key).await?;
    let found = found.ok_or_else(|| ApiError::not_found(format!("environment {env}")));
    Ok(found?.body)
}

async fn create(
    State(state): State<MgmtState>,
    Path(o): Path<String>,
    Json(mut body): Json<Environment>,
) -> ApiResult<Json<Environment>> {
    check_org(&state, &o)?;
    if body.name.is_empty() {
        return Err(ApiError::invalid("an environment needs a name"));
    }
    body.created_at = now_millis();
    body.last_modified_at = body.created_at.clone();
    body.state = "ACTIVE".into();
    let key = org_key(&o, EntityKind::Environment, &body.name);
    records::create(state.entities.as_ref(), &key, &body).await?;
    Ok(Json(body))
}

pub async fn names(state: &MgmtState) -> ApiResult<Vec<String>> {
    let (store, o) = (state.entities.as_ref(), &state.organization);
    let all: Vec<Environment> =
        records::list(store, o, &Scope::Organization, EntityKind::Environment).await?;
    Ok(all.into_iter().map(|e| e.name).collect())
}

async fn list(
    State(state): State<MgmtState>,
    Path(o): Path<String>,
) -> ApiResult<Json<Vec<String>>> {
    check_org(&state, &o)?;
    Ok(Json(names(&state).await?))
}

async fn one(
    State(state): State<MgmtState>,
    Path((o, env)): Path<(String, String)>,
) -> ApiResult<Json<Environment>> {
    check_org(&state, &o)?;
    Ok(Json(require(&state, &env).await?))
}

async fn delete(
    State(state): State<MgmtState>,
    Path((o, env)): Path<(String, String)>,
) -> ApiResult<Json<Environment>> {
    check_org(&state, &o)?;
    let found = require(&state, &env).await?;
    records::delete(
        state.entities.as_ref(),
        &org_key(&o, EntityKind::Environment, &env),
    )
    .await?;
    Ok(Json(found))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&org("/environments"), get(list).post(create))
        .route(&org("/environments/{env}"), get(one).delete(delete))
}
