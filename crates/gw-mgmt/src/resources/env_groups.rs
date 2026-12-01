//! `envgroups`: host names that lead to environments.

use crate::error::{ApiError, ApiResult};
use crate::operation;
use crate::page_token::PageToken;
use crate::path::{check_org, org};
use crate::records;
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::{now_millis, org_key, EnvGroup};
use gw_core::ports::{EntityKind, Scope};
use serde::Deserialize;
use serde_json::{json, Value};

type OneGroup = Path<(String, String)>;

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct GroupQuery {
    name: String,
    update_mask: String,
}

fn done(state: &MgmtState, verb: &str, group: &EnvGroup) -> Json<Value> {
    let target = format!(
        "organizations/{}/envgroups/{}",
        state.organization, group.name
    );
    Json(operation::finished(
        &state.organization,
        verb,
        &target,
        json!(group),
    ))
}

async fn create(
    State(s): State<MgmtState>,
    Path(o): Path<String>,
    Query(q): Query<GroupQuery>,
    Json(mut body): Json<EnvGroup>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    if !q.name.is_empty() {
        body.name = q.name;
    }
    if body.name.is_empty() || body.hostnames.is_empty() {
        return Err(ApiError::invalid(
            "an environment group needs a name and hostnames",
        ));
    }
    body.created_at = now_millis();
    body.last_modified_at = body.created_at.clone();
    body.state = "ACTIVE".into();
    records::create(
        s.entities.as_ref(),
        &org_key(&o, EntityKind::EnvGroup, &body.name),
        &body,
    )
    .await?;
    Ok(done(&s, "INSERT", &body))
}

/// "The page size defaults to 25."
const GROUPS_PER_PAGE: usize = 25;

async fn list(
    State(s): State<MgmtState>,
    Path(o): Path<String>,
    Query(paging): Query<PageToken>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let all: Vec<EnvGroup> = records::list(
        s.entities.as_ref(),
        &o,
        &Scope::Organization,
        EntityKind::EnvGroup,
    )
    .await?;
    let page = paging.page(all, |g| g.name.as_str(), GROUPS_PER_PAGE)?;
    Ok(Json(page.shown("environmentGroups", |g| json!(g))))
}

async fn one(State(s): State<MgmtState>, Path((o, g)): OneGroup) -> ApiResult<Json<EnvGroup>> {
    check_org(&s, &o)?;
    Ok(Json(
        records::get(s.entities.as_ref(), &org_key(&o, EntityKind::EnvGroup, &g))
            .await?
            .body,
    ))
}

/// Only `hostnames` can be changed, as in Apigee.
async fn patch(
    State(s): State<MgmtState>,
    Path((o, g)): OneGroup,
    Query(q): Query<GroupQuery>,
    Json(body): Json<EnvGroup>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let key = org_key(&o, EntityKind::EnvGroup, &g);
    let mut current = records::get::<EnvGroup>(s.entities.as_ref(), &key).await?;
    if q.update_mask.is_empty() || q.update_mask.split(',').any(|f| f.trim() == "hostnames") {
        current.body.hostnames = body.hostnames;
    }
    current.body.last_modified_at = now_millis();
    records::update(s.entities.as_ref(), &key, &current.body, current.version).await?;
    Ok(done(&s, "UPDATE", &current.body))
}

async fn delete(State(s): State<MgmtState>, Path((o, g)): OneGroup) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let key = org_key(&o, EntityKind::EnvGroup, &g);
    let current = records::get::<EnvGroup>(s.entities.as_ref(), &key).await?;
    for attachment in super::attachments::of_group(&s, &g).await? {
        let name = gw_control::records::Attachment::record_name(&g, &attachment.environment);
        records::delete(
            s.entities.as_ref(),
            &org_key(&o, EntityKind::EnvGroupAttachment, &name),
        )
        .await?;
    }
    records::delete(s.entities.as_ref(), &key).await?;
    Ok(done(&s, "DELETE", &current.body))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&org("/envgroups"), get(list).post(create))
        .route(
            &org("/envgroups/{group}"),
            get(one).patch(patch).delete(delete),
        )
}
