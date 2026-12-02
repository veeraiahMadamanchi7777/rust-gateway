//! `environments`: create and delete (each answers a finished
//! `Operation`), list and get. Update is in `environment_update.rs`.

use crate::error::{ApiError, ApiResult};
use crate::operation;
use crate::path::{check_org, org};
use crate::records;
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::{org_key, Environment};
use gw_core::ports::{EntityKind, Scope};
use serde::Deserialize;
use serde_json::{json, Value};

/// The environment must exist before anything is put in it.
pub async fn require(state: &MgmtState, env: &str) -> ApiResult<Environment> {
    let key = org_key(&state.organization, EntityKind::Environment, env);
    let found = records::find(state.entities.as_ref(), &key).await?;
    let found = found.ok_or_else(|| ApiError::not_found(format!("environment {env}")));
    Ok(found?.body)
}

/// `^[.\p{Alnum}-_]{1,255}$`
fn valid_name(name: &str) -> bool {
    let allowed = |c: char| c.is_alphanumeric() || ".-_".contains(c);
    (1..=255).contains(&name.chars().count()) && name.chars().all(allowed)
}

fn target(o: &str, name: &str) -> String {
    format!("organizations/{o}/environments/{name}")
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CreateQuery {
    name: Option<String>,
}

async fn create(
    State(state): State<MgmtState>,
    Path(o): Path<String>,
    Query(query): Query<CreateQuery>,
    Json(mut body): Json<Environment>,
) -> ApiResult<Json<Value>> {
    check_org(&state, &o)?;
    if let Some(name) = query.name {
        body.name = name;
    }
    if !valid_name(&body.name) {
        let message = format!(
            "environment name `{}` must match ^[.\\p{{Alnum}}-_]{{1,255}}$",
            body.name
        );
        return Err(ApiError::invalid(message));
    }
    body.created_at = state.now_text();
    body.last_modified_at = body.created_at.clone();
    body.state = "ACTIVE".into();
    let key = org_key(&o, EntityKind::Environment, &body.name);
    records::create(state.entities.as_ref(), &key, &body).await?;
    let done = operation::finished(&o, "INSERT", &target(&o, &body.name), json!(body));
    Ok(Json(done))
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
) -> ApiResult<Json<Value>> {
    check_org(&state, &o)?;
    let found = require(&state, &env).await?;
    records::delete(
        state.entities.as_ref(),
        &org_key(&o, EntityKind::Environment, &env),
    )
    .await?;
    Ok(Json(operation::finished(
        &o,
        "DELETE",
        &target(&o, &env),
        json!(found),
    )))
}

pub fn routes() -> Router<MgmtState> {
    use crate::resources::environment_update::{modify, update};
    Router::new()
        .route(&org("/environments"), get(list).post(create))
        .route(
            &org("/environments/{env}"),
            get(one)
                .delete(delete)
                .put(update)
                .post(update)
                .patch(modify),
        )
}
