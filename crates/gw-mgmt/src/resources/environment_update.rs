//! Updating an environment: `update` / `updateEnvironment` (PUT or POST,
//! the whole environment; properties left out are removed; the deployment
//! and proxy types cannot change) and `modifyEnvironment` (PATCH with an
//! `updateMask` of `nodeConfig`, answering an `Operation`).

use super::environments::require;
use crate::error::{ApiError, ApiResult};
use crate::operation;
use crate::path::check_org;
use crate::records;
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::Json;
use gw_control::records::{now_millis, org_key, Environment};
use gw_core::ports::EntityKind;
use serde::Deserialize;
use serde_json::{json, Value};

type OneEnv = Path<(String, String)>;

/// Set when the environment is created; never changed after.
const FIXED: [&str; 2] = ["deploymentType", "apiProxyType"];

async fn write(s: &MgmtState, env: &Environment) -> ApiResult<()> {
    let key = org_key(&s.organization, EntityKind::Environment, &env.name);
    let current = records::get::<Environment>(s.entities.as_ref(), &key).await?;
    records::update(s.entities.as_ref(), &key, env, current.version).await?;
    Ok(())
}

pub async fn update(
    State(s): State<MgmtState>,
    Path((o, e)): OneEnv,
    Json(mut body): Json<Environment>,
) -> ApiResult<Json<Environment>> {
    check_org(&s, &o)?;
    let current = require(&s, &e).await?;
    for field in FIXED {
        let (was, asked) = (current.more.get(field), body.more.get(field));
        if asked.is_some() && asked != was {
            return Err(ApiError::invalid(format!("{field} cannot be changed")));
        }
        if let Some(was) = was {
            body.more.insert(field.to_string(), was.clone());
        }
    }
    body.name = e;
    body.created_at = current.created_at;
    body.state = current.state;
    body.last_modified_at = now_millis();
    write(&s, &body).await?;
    Ok(Json(body))
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Mask {
    update_mask: String,
}

pub async fn modify(
    State(s): State<MgmtState>,
    Path((o, e)): OneEnv,
    Query(mask): Query<Mask>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let mut env = require(&s, &e).await?;
    for field in mask.update_mask.split(',').map(str::trim) {
        if field != "nodeConfig" {
            let message = format!("updateMask `{field}`: only nodeConfig can be updated");
            return Err(ApiError::invalid(message));
        }
    }
    env.more
        .insert("nodeConfig".into(), body["nodeConfig"].clone());
    env.last_modified_at = now_millis();
    write(&s, &env).await?;
    let target = format!("organizations/{o}/environments/{e}");
    Ok(Json(operation::finished(&o, "UPDATE", &target, json!(env))))
}
