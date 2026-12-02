//! `developers/{developer}/apps`. Creating an app generates its first key,
//! associated with the app's API products.

use crate::error::{ApiError, ApiResult};
use crate::ids;
use crate::path::{check_org, org};
use crate::records;
use crate::resources::{consumers, new_key, view};
use crate::state::MgmtState;
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_core::ports::EntityKind;
use gw_domain::entities::{key, App, Attribute};
use serde_json::Value;

type OneApp = Path<(String, String, String)>;

pub fn attributes(body: &Value) -> Vec<Attribute> {
    serde_json::from_value(body["attributes"].clone()).unwrap_or_default()
}

async fn create(
    State(s): State<MgmtState>,
    Path((o, d)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let name = body["name"].as_str().filter(|n| !n.is_empty());
    let name = name.ok_or_else(|| ApiError::invalid("an app needs a name"))?;
    let mut developer = consumers::developer(&s, &d).await?;
    if consumers::app(&s, &d, name).await.is_ok() {
        return Err(ApiError::exists(format!("app {name}")));
    }
    let now = s.now_millis();
    let mut credential =
        new_key::credential(now, None, None, new_key::number(&body["keyExpiresIn"]));
    credential.api_products = new_key::products(&s, &new_key::names(&body["apiProducts"])).await?;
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
        ..App::default()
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
    Ok(Json(view::app(&app)))
}

async fn one(State(s): State<MgmtState>, Path((o, d, a)): OneApp) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    Ok(Json(view::app(&consumers::app(&s, &d, &a).await?.1.body)))
}

async fn delete(State(s): State<MgmtState>, Path((o, d, a)): OneApp) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let (developer, current) = consumers::app(&s, &d, &a).await?;
    gw_domain::entities::delete_app(s.entities.as_ref(), &o, &current.body).await?;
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
    Ok(Json(view::app(&current.body)))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(
            &org("/developers/{developer}/apps"),
            get(crate::resources::app_list::list).post(create),
        )
        .route(
            &org("/developers/{developer}/apps/{app}"),
            get(one)
                .put(crate::resources::app_update::update)
                .post(crate::resources::app_update::post)
                .delete(delete),
        )
}
