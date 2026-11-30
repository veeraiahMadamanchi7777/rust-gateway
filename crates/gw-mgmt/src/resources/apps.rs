//! `developers/{developer}/apps`. Creating an app generates its first key,
//! associated with the app's API products.

use super::{consumers, new_key};
use crate::error::{ApiError, ApiResult};
use crate::ids;
use crate::path::{check_org, org};
use crate::records;
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use gw_core::ports::EntityKind;
use gw_kit::entities::{key, App, Attribute};
use serde::Deserialize;
use serde_json::{json, Value};

type OneApp = Path<(String, String, String)>;

#[derive(Deserialize, Default)]
#[serde(default)]
struct Action {
    action: String,
}

fn attributes(body: &Value) -> Vec<Attribute> {
    serde_json::from_value(body["attributes"].clone()).unwrap_or_default()
}

async fn create(
    State(s): State<MgmtState>,
    Path((o, d)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<App>> {
    check_org(&s, &o)?;
    let name = body["name"].as_str().filter(|n| !n.is_empty());
    let name = name.ok_or_else(|| ApiError::invalid("an app needs a name"))?;
    let mut developer = consumers::developer(&s, &d).await?;
    if consumers::app(&s, &d, name).await.is_ok() {
        return Err(ApiError::exists(format!("app {name}")));
    }
    let mut credential = new_key::credential(None, None, new_key::number(&body["keyExpiresIn"]));
    credential.api_products = new_key::products(&s, &new_key::names(&body["apiProducts"])).await?;
    let now = ids::now_millis();
    let app = App {
        app_id: ids::uuid(),
        name: name.to_string(),
        status: "approved".into(),
        developer_id: developer.body.developer_id.clone(),
        callback_url: body["callbackUrl"].as_str().unwrap_or_default().to_string(),
        app_family: "default".into(),
        attributes: attributes(&body),
        scopes: new_key::names(&body["scopes"]),
        credentials: vec![credential],
        created_at: now,
        last_modified_at: now,
    };
    consumers::save_app(&s, &app, None).await?;
    developer.body.apps.push(app.name.clone());
    let developer_key = key(&o, EntityKind::Developer, &developer.body.developer_id);
    records::update(
        s.entities.as_ref(),
        &developer_key,
        &developer.body,
        developer.version,
    )
    .await?;
    Ok(Json(app))
}

async fn list(
    State(s): State<MgmtState>,
    Path((o, d)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let developer = consumers::developer(&s, &d).await?.body;
    Ok(Json(
        json!({ "app": consumers::apps_of(&s, &developer.developer_id).await? }),
    ))
}

async fn one(State(s): State<MgmtState>, Path((o, d, a)): OneApp) -> ApiResult<Json<App>> {
    check_org(&s, &o)?;
    Ok(Json(consumers::app(&s, &d, &a).await?.1.body))
}

async fn update(
    State(s): State<MgmtState>,
    Path((o, d, a)): OneApp,
    Json(body): Json<Value>,
) -> ApiResult<Json<App>> {
    check_org(&s, &o)?;
    let (_, mut current) = consumers::app(&s, &d, &a).await?;
    let app = &mut current.body;
    if let Some(url) = body["callbackUrl"].as_str() {
        app.callback_url = url.to_string();
    }
    if body.get("attributes").is_some() {
        app.attributes = attributes(&body);
    }
    if body.get("scopes").is_some() {
        app.scopes = new_key::names(&body["scopes"]);
    }
    app.last_modified_at = ids::now_millis();
    consumers::save_app(&s, app, Some(current.version)).await?;
    Ok(Json(current.body))
}

/// `POST .../apps/{app}?action=approve|revoke`.
async fn set_status(
    State(s): State<MgmtState>,
    Path((o, d, a)): OneApp,
    Query(q): Query<Action>,
) -> ApiResult<StatusCode> {
    check_org(&s, &o)?;
    let status = consumers::status_for(&q.action)?;
    let (_, mut current) = consumers::app(&s, &d, &a).await?;
    current.body.status = status.to_string();
    consumers::save_app(&s, &current.body, Some(current.version)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete(State(s): State<MgmtState>, Path((o, d, a)): OneApp) -> ApiResult<Json<App>> {
    check_org(&s, &o)?;
    let (developer, current) = consumers::app(&s, &d, &a).await?;
    gw_kit::entities::delete_app(s.entities.as_ref(), &o, &current.body).await?;
    let mut developer = consumers::developer(&s, &developer.developer_id).await?;
    developer.body.apps.retain(|name| name != &a);
    let developer_key = key(&o, EntityKind::Developer, &developer.body.developer_id);
    records::update(
        s.entities.as_ref(),
        &developer_key,
        &developer.body,
        developer.version,
    )
    .await?;
    Ok(Json(current.body))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&org("/developers/{developer}/apps"), get(list).post(create))
        .route(
            &org("/developers/{developer}/apps/{app}"),
            get(one).put(update).post(set_status).delete(delete),
        )
}
