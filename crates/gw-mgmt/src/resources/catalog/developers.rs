//! `developers`: addressed by email or developer id.

use crate::error::{ApiError, ApiResult};
use crate::ids;
use crate::path::{check_org, org};
use crate::records;
use crate::resources::{consumers, view};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use gw_core::ports::EntityKind;
use gw_domain::entities::{key, Developer};
use serde::Deserialize;
use serde_json::Value;

type OneDeveloper = Path<(String, String)>;

#[derive(Deserialize, Default)]
#[serde(default)]
struct Action {
    action: String,
}

async fn create(
    State(s): State<MgmtState>,
    Path(o): Path<String>,
    Json(mut body): Json<Developer>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    if body.email.is_empty() {
        return Err(ApiError::invalid("a developer needs an email"));
    }
    body.email = body.email.to_lowercase();
    if consumers::developer(&s, &body.email).await.is_ok() {
        return Err(ApiError::exists(format!("developer {}", body.email)));
    }
    body.developer_id = ids::uuid();
    body.status = "active".into();
    body.apps.clear();
    body.created_at = s.now_millis();
    body.last_modified_at = body.created_at;
    records::create(
        s.entities.as_ref(),
        &key(&o, EntityKind::Developer, &body.developer_id),
        &body,
    )
    .await?;
    Ok(Json(view::developer(&body)))
}

async fn one(State(s): State<MgmtState>, Path((o, d)): OneDeveloper) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    Ok(Json(view::developer(
        &consumers::developer(&s, &d).await?.body,
    )))
}

async fn update(
    State(s): State<MgmtState>,
    Path((o, d)): OneDeveloper,
    Json(body): Json<Developer>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let mut current = consumers::developer(&s, &d).await?;
    let developer = &mut current.body;
    developer.first_name = body.first_name;
    developer.last_name = body.last_name;
    developer.user_name = body.user_name;
    developer.attributes = body.attributes;
    developer.last_modified_at = s.now_millis();
    let developer_key = key(&o, EntityKind::Developer, &developer.developer_id);
    records::update(
        s.entities.as_ref(),
        &developer_key,
        developer,
        current.version,
    )
    .await?;
    Ok(Json(view::developer(&current.body)))
}

/// `POST developers/{d}?action=active|inactive` (setDeveloperStatus).
async fn set_status(
    State(s): State<MgmtState>,
    Path((o, d)): OneDeveloper,
    Query(q): Query<Action>,
) -> ApiResult<StatusCode> {
    check_org(&s, &o)?;
    if !matches!(q.action.as_str(), "active" | "inactive") {
        return Err(ApiError::invalid("action must be active or inactive"));
    }
    let mut current = consumers::developer(&s, &d).await?;
    current.body.status = q.action;
    let developer_key = key(&o, EntityKind::Developer, &current.body.developer_id);
    records::update(
        s.entities.as_ref(),
        &developer_key,
        &current.body,
        current.version,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete(State(s): State<MgmtState>, Path((o, d)): OneDeveloper) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let current = consumers::developer(&s, &d).await?.body;
    for app in consumers::apps_of(&s, &current.developer_id).await? {
        gw_domain::entities::delete_app(s.entities.as_ref(), &o, &app).await?;
    }
    records::delete(
        s.entities.as_ref(),
        &key(&o, EntityKind::Developer, &current.developer_id),
    )
    .await?;
    Ok(Json(view::developer(&current)))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(
            &org("/developers"),
            get(crate::resources::developer_list::list).post(create),
        )
        .route(
            &org("/developers/{developer}"),
            get(one).put(update).post(set_status).delete(delete),
        )
}
