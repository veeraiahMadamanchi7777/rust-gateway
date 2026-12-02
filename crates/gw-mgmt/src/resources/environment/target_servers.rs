//! `environments/{env}/targetservers`: the backends a target endpoint's
//! `<LoadBalancer>` names. The body is Apigee's `TargetServer`, kept as
//! given so fields this gateway does not use survive.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, env};
use crate::records;
use crate::resources::environments;
use crate::state::MgmtState;
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::env_key;
use gw_core::ports::{EntityKind, Scope};
use serde_json::Value;

type OneServer = Path<(String, String, String)>;

fn named(body: &Value) -> ApiResult<String> {
    let name = body["name"].as_str().filter(|n| !n.is_empty());
    let name = name.ok_or_else(|| ApiError::invalid("a target server needs a name"))?;
    if body["host"].as_str().is_none_or(str::is_empty) {
        return Err(ApiError::invalid("a target server needs a host"));
    }
    Ok(name.to_string())
}

async fn create(
    State(s): State<MgmtState>,
    Path((o, e)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    environments::require(&s, &e).await?;
    let name = named(&body)?;
    records::create(
        s.entities.as_ref(),
        &env_key(&o, &e, EntityKind::TargetServer, &name),
        &body,
    )
    .await?;
    Ok(Json(body))
}

async fn list(
    State(s): State<MgmtState>,
    Path((o, e)): Path<(String, String)>,
) -> ApiResult<Json<Vec<String>>> {
    check_org(&s, &o)?;
    let scope = Scope::Environment(e);
    let all: Vec<Value> =
        records::list(s.entities.as_ref(), &o, &scope, EntityKind::TargetServer).await?;
    Ok(Json(
        all.iter()
            .filter_map(|t| t["name"].as_str().map(str::to_string))
            .collect(),
    ))
}

async fn one(State(s): State<MgmtState>, Path((o, e, n)): OneServer) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let key = env_key(&o, &e, EntityKind::TargetServer, &n);
    Ok(Json(records::get(s.entities.as_ref(), &key).await?.body))
}

async fn update(
    State(s): State<MgmtState>,
    Path((o, e, n)): OneServer,
    Json(mut body): Json<Value>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    body["name"] = Value::String(n.clone());
    named(&body)?;
    let key = env_key(&o, &e, EntityKind::TargetServer, &n);
    let current = records::get::<Value>(s.entities.as_ref(), &key).await?;
    records::update(s.entities.as_ref(), &key, &body, current.version).await?;
    Ok(Json(body))
}

async fn delete(State(s): State<MgmtState>, Path((o, e, n)): OneServer) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let key = env_key(&o, &e, EntityKind::TargetServer, &n);
    let current = records::get::<Value>(s.entities.as_ref(), &key).await?;
    records::delete(s.entities.as_ref(), &key).await?;
    Ok(Json(current.body))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&env("/targetservers"), get(list).post(create))
        .route(
            &env("/targetservers/{name}"),
            get(one).put(update).delete(delete),
        )
}
