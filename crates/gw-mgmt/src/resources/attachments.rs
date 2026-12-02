//! `envgroups/{group}/attachments`: which environments a group leads to.
//! An attachment's name is the environment's name.

use super::environments;
use crate::error::{ApiError, ApiResult};
use crate::operation;
use crate::page_token::PageToken;
use crate::path::{check_org, org};
use crate::records;
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::{now_millis, org_key, Attachment, EnvGroup};
use gw_core::ports::{EntityKind, Scope};
use serde_json::{json, Value};

pub async fn of_group(state: &MgmtState, group: &str) -> ApiResult<Vec<Attachment>> {
    let (store, o) = (state.entities.as_ref(), &state.organization);
    let all: Vec<Attachment> = records::list(
        store,
        o,
        &Scope::Organization,
        EntityKind::EnvGroupAttachment,
    )
    .await?;
    Ok(all.into_iter().filter(|a| a.envgroup == group).collect())
}

fn done(state: &MgmtState, verb: &str, attachment: &Attachment) -> Json<Value> {
    let target = format!(
        "organizations/{}/envgroups/{}/attachments/{}",
        state.organization, attachment.envgroup, attachment.name
    );
    let resource = json!({"name": attachment.name, "environment": attachment.environment,
                          "createdAt": attachment.created_at, "environmentGroupId": attachment.envgroup});
    Json(operation::finished(
        &state.organization,
        verb,
        &target,
        resource,
    ))
}

async fn create(
    State(s): State<MgmtState>,
    Path((o, g)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    records::get::<EnvGroup>(s.entities.as_ref(), &org_key(&o, EntityKind::EnvGroup, &g)).await?;
    let env = body["environment"].as_str().unwrap_or_default();
    if env.is_empty() {
        return Err(ApiError::invalid("an attachment needs an environment"));
    }
    environments::require(&s, env).await?;
    let attachment = Attachment {
        name: env.to_string(),
        environment: env.to_string(),
        envgroup: g.clone(),
        created_at: now_millis(),
    };
    let key = org_key(
        &o,
        EntityKind::EnvGroupAttachment,
        &Attachment::record_name(&g, env),
    );
    records::create(s.entities.as_ref(), &key, &attachment).await?;
    Ok(done(&s, "INSERT", &attachment))
}

async fn list(
    State(s): State<MgmtState>,
    Path((o, g)): Path<(String, String)>,
    Query(paging): Query<PageToken>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let all = of_group(&s, &g).await?;
    let page = paging.page(all, |a| a.name.as_str(), 25)?;
    Ok(Json(page.shown("environmentGroupAttachments", |a| {
        json!({"name": a.name, "environment": a.environment,
               "createdAt": a.created_at, "environmentGroupId": a.envgroup})
    })))
}

async fn delete(
    State(s): State<MgmtState>,
    Path((o, g, name)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let key = org_key(
        &o,
        EntityKind::EnvGroupAttachment,
        &Attachment::record_name(&g, &name),
    );
    let current = records::get::<Attachment>(s.entities.as_ref(), &key).await?;
    records::delete(s.entities.as_ref(), &key).await?;
    Ok(done(&s, "DELETE", &current.body))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(
            &org("/envgroups/{group}/attachments"),
            get(list).post(create),
        )
        .route(
            &org("/envgroups/{group}/attachments/{name}"),
            axum::routing::delete(delete),
        )
}
