//! `environments/{env}/flowhooks/{point}`: attach a shared flow to one of
//! the four hook points, or detach it.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, env};
use crate::records;
use crate::state::MgmtState;
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::{env_key, org_key, FlowHook, HOOK_POINTS};
use gw_core::ports::EntityKind;

type OneHook = Path<(String, String, String)>;

fn point(name: &str) -> ApiResult<()> {
    match HOOK_POINTS.contains(&name) {
        true => Ok(()),
        false => Err(ApiError::not_found(format!("flow hook {name}"))),
    }
}

async fn list(
    State(s): State<MgmtState>,
    Path((o, e)): Path<(String, String)>,
) -> ApiResult<Json<Vec<&'static str>>> {
    check_org(&s, &o)?;
    crate::resources::environments::require(&s, &e).await?;
    Ok(Json(HOOK_POINTS.to_vec()))
}

async fn one(State(s): State<MgmtState>, Path((o, e, p)): OneHook) -> ApiResult<Json<FlowHook>> {
    check_org(&s, &o)?;
    point(&p)?;
    let found = records::find::<FlowHook>(
        s.entities.as_ref(),
        &env_key(&o, &e, EntityKind::FlowHook, &p),
    )
    .await?;
    let empty = FlowHook {
        flow_hook_point: p,
        ..Default::default()
    };
    Ok(Json(found.map_or(empty, |f| f.body)))
}

async fn attach(
    State(s): State<MgmtState>,
    Path((o, e, p)): OneHook,
    Json(mut body): Json<FlowHook>,
) -> ApiResult<Json<FlowHook>> {
    check_org(&s, &o)?;
    point(&p)?;
    crate::resources::environments::require(&s, &e).await?;
    let shared_flow = org_key(&o, EntityKind::SharedFlow, &body.shared_flow);
    if s.entities.get(&shared_flow).await?.is_none() {
        return Err(ApiError::invalid(format!(
            "shared flow {} does not exist",
            body.shared_flow
        )));
    }
    body.flow_hook_point = p.clone();
    records::upsert(
        s.entities.as_ref(),
        &env_key(&o, &e, EntityKind::FlowHook, &p),
        &body,
    )
    .await?;
    Ok(Json(body))
}

async fn detach(State(s): State<MgmtState>, Path((o, e, p)): OneHook) -> ApiResult<Json<FlowHook>> {
    check_org(&s, &o)?;
    point(&p)?;
    let key = env_key(&o, &e, EntityKind::FlowHook, &p);
    let current = records::get::<FlowHook>(s.entities.as_ref(), &key).await?;
    records::delete(s.entities.as_ref(), &key).await?;
    Ok(Json(current.body))
}

pub fn routes() -> Router<MgmtState> {
    Router::new().route(&env("/flowhooks"), get(list)).route(
        &env("/flowhooks/{point}"),
        get(one).put(attach).delete(detach),
    )
}
