//! `environments/{env}/references`: create, get, update (PUT, the whole
//! reference), delete and list. Bodies are Apigee's `Reference`, stored as
//! the `EntityKind::Reference` record the runtime reads for `ref://`.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, env};
use crate::records;
use crate::resources::{environments, keystores};
use crate::state::MgmtState;
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::env_key;
use gw_core::ports::{EntityKey, EntityKind, Scope};
use gw_domain::entities::Reference;

type One = Path<(String, String, String)>;

fn record_key(state: &MgmtState, env: &str, name: &str) -> EntityKey {
    env_key(&state.organization, env, EntityKind::Reference, name)
}

/// `name` matches `[\w\s-.]+`, `resourceType` is `KeyStore` or
/// `TrustStore`, and `refers` names a keystore of the environment.
async fn check(state: &MgmtState, env: &str, reference: &Reference) -> ApiResult<()> {
    let name_ok = !reference.name.is_empty() && keystores::valid_name(&reference.name);
    if !name_ok {
        let message = format!("reference name `{}` must match [\\w\\s-.]+", reference.name);
        return Err(ApiError::invalid(message));
    }
    if !matches!(reference.resource_type.as_str(), "KeyStore" | "TrustStore") {
        let message = format!(
            "resourceType must be KeyStore or TrustStore, not `{}`",
            reference.resource_type
        );
        return Err(ApiError::invalid(message));
    }
    if reference.refers.is_empty() {
        return Err(ApiError::invalid("a reference needs refers"));
    }
    let found = records::find::<serde_json::Value>(
        state.entities.as_ref(),
        &keystores::record_key(state, env, &reference.refers),
    )
    .await?;
    match found {
        Some(_) => Ok(()),
        None => Err(ApiError::invalid(format!(
            "refers: keystore `{}` does not exist in environment {env}",
            reference.refers
        ))),
    }
}

async fn create(
    State(s): State<MgmtState>,
    Path((o, e)): Path<(String, String)>,
    Json(body): Json<Reference>,
) -> ApiResult<Json<Reference>> {
    check_org(&s, &o)?;
    environments::require(&s, &e).await?;
    check(&s, &e, &body).await?;
    records::create(s.entities.as_ref(), &record_key(&s, &e, &body.name), &body).await?;
    Ok(Json(body))
}

async fn list(
    State(s): State<MgmtState>,
    Path((o, e)): Path<(String, String)>,
) -> ApiResult<Json<Vec<String>>> {
    check_org(&s, &o)?;
    environments::require(&s, &e).await?;
    let scope = Scope::Environment(e);
    let all: Vec<Reference> =
        records::list(s.entities.as_ref(), &o, &scope, EntityKind::Reference).await?;
    Ok(Json(all.into_iter().map(|r| r.name).collect()))
}

async fn one(State(s): State<MgmtState>, Path((o, e, n)): One) -> ApiResult<Json<Reference>> {
    check_org(&s, &o)?;
    let found = records::get(s.entities.as_ref(), &record_key(&s, &e, &n)).await?;
    Ok(Json(found.body))
}

/// PUT semantics: the body replaces the reference whole. The name is the
/// one in the path.
async fn update(
    State(s): State<MgmtState>,
    Path((o, e, n)): One,
    Json(mut body): Json<Reference>,
) -> ApiResult<Json<Reference>> {
    check_org(&s, &o)?;
    let key = record_key(&s, &e, &n);
    let current = records::get::<Reference>(s.entities.as_ref(), &key).await?;
    body.name = n;
    check(&s, &e, &body).await?;
    records::update(s.entities.as_ref(), &key, &body, current.version).await?;
    Ok(Json(body))
}

async fn delete(State(s): State<MgmtState>, Path((o, e, n)): One) -> ApiResult<Json<Reference>> {
    check_org(&s, &o)?;
    let key = record_key(&s, &e, &n);
    let current = records::get::<Reference>(s.entities.as_ref(), &key).await?;
    records::delete(s.entities.as_ref(), &key).await?;
    Ok(Json(current.body))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&env("/references"), get(list).post(create))
        .route(
            &env("/references/{reference}"),
            get(one).put(update).delete(delete),
        )
}
