//! `appgroups`: create, get, list (`pageSize`, `pageToken`, a `status`,
//! `channelId` or `channelUri` filter, `totalSize`), update (PUT: the
//! group replaced; `action=active|inactive` sets the status) and delete.

use crate::error::{ApiError, ApiResult};
use crate::ids;
use crate::page_token::PageToken;
use crate::path::{check_org, org};
use crate::records;
use crate::resources::app_group_store::{group_view, load, record_key, AppGroup};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use bytes::Bytes;
use gw_core::ports::{EntityKind, Scope};
use serde::Deserialize;
use serde_json::{json, Value};

/// "A-Z0-9._-$ %" (letters of either case).
fn valid_name(name: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || "._-$ %".contains(c);
    !name.is_empty() && name.chars().all(allowed)
}

async fn create(
    State(s): State<MgmtState>,
    Path(o): Path<String>,
    Json(mut group): Json<AppGroup>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    if !valid_name(&group.name) {
        return Err(ApiError::invalid(format!(
            "AppGroup name `{}` may hold A-Z0-9._-$ % only",
            group.name
        )));
    }
    group.app_group_id = ids::uuid();
    group.organization = o;
    group.status = "active".into();
    group.created_at = s.now_millis();
    group.last_modified_at = group.created_at;
    group.apps.clear();
    records::create(s.entities.as_ref(), &record_key(&s, &group.name), &group).await?;
    Ok(Json(group_view(&group)))
}

async fn one(
    State(s): State<MgmtState>,
    Path((o, g)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    Ok(Json(group_view(&load(&s, &g).await?.body)))
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct ListQuery {
    filter: Option<String>,
    page_size: Option<String>,
    page_token: Option<String>,
}

fn keeps(filter: &Option<String>, group: &AppGroup) -> ApiResult<bool> {
    let Some(filter) = filter else {
        return Ok(true);
    };
    let (field, value) = filter.split_once('=').unwrap_or((filter, ""));
    match field.trim() {
        "status" => Ok(group.status == value.trim()),
        "channelId" => Ok(group.channel_id == value.trim()),
        "channelUri" => Ok(group.channel_uri == value.trim()),
        other => Err(ApiError::invalid(format!(
            "filter on `{other}`: only status, channelId or channelUri"
        ))),
    }
}

async fn list(
    State(s): State<MgmtState>,
    Path(o): Path<String>,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let all: Vec<AppGroup> = records::list(
        s.entities.as_ref(),
        &o,
        &Scope::Organization,
        EntityKind::AppGroup,
    )
    .await?;
    let mut kept = Vec::new();
    for group in all {
        if keeps(&q.filter, &group)? {
            kept.push(group);
        }
    }
    let total = kept.len();
    let paging = PageToken {
        page_size: q.page_size,
        page_token: q.page_token,
    };
    let mut body = paging
        .page(kept, |g| g.name.as_str(), 1000)?
        .shown("appGroups", |g| group_view(&g));
    body["totalSize"] = json!(total);
    Ok(Json(body))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Action {
    action: Option<String>,
}

fn status_of(action: Option<&str>) -> ApiResult<Option<String>> {
    match action {
        None => Ok(None),
        Some(a @ ("active" | "inactive")) => Ok(Some(a.to_string())),
        Some(other) => Err(ApiError::invalid(format!(
            "action must be active or inactive, not `{other}`"
        ))),
    }
}

/// The given group replaces the stored one; its identity, status, times
/// and apps stay.
fn replace(group: &mut AppGroup, mut given: AppGroup) -> ApiResult<()> {
    if !given.name.is_empty() && given.name != group.name {
        return Err(ApiError::invalid(
            "the name of an AppGroup cannot be changed",
        ));
    }
    given.name = group.name.clone();
    given.app_group_id = group.app_group_id.clone();
    given.organization = group.organization.clone();
    given.status = group.status.clone();
    given.created_at = group.created_at;
    given.apps = std::mem::take(&mut group.apps);
    *group = given;
    Ok(())
}

async fn update(
    State(s): State<MgmtState>,
    Path((o, g)): Path<(String, String)>,
    Query(q): Query<Action>,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let status = status_of(q.action.as_deref())?;
    let given: Option<AppGroup> = match status {
        Some(_) => None,
        None => Some(
            serde_json::from_slice(&body)
                .map_err(|e| ApiError::invalid(format!("not an AppGroup: {e}")))?,
        ),
    };
    let shown = crate::resources::app_group_store::edit(&s, &g, |group| {
        if let Some(given) = given {
            replace(group, given)?;
        }
        if let Some(status) = status {
            group.status = status;
        }
        group.last_modified_at = s.now_millis();
        Ok(group_view(group))
    });
    Ok(Json(shown.await?))
}

async fn delete(
    State(s): State<MgmtState>,
    Path((o, g)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let found = load(&s, &g).await?;
    records::delete(s.entities.as_ref(), &record_key(&s, &g)).await?;
    let (store, org) = (s.entities.as_ref(), &s.organization);
    gw_domain::entities::sync_group_apps(store, org, &found.body.apps, &[]).await?;
    Ok(Json(group_view(&found.body)))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&org("/appgroups"), get(list).post(create))
        .route(
            &org("/appgroups/{group}"),
            get(one).put(update).delete(delete),
        )
        .merge(crate::resources::app_group_apps::routes())
        .merge(crate::resources::app_group_keys::routes())
}
