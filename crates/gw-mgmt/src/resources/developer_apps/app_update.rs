//! Changing a developer app: `update` (PUT; the name and scopes cannot
//! change, the attributes are replaced, new API products get a new key)
//! and `generateKeyPairOrUpdateDeveloperAppStatus` (POST: with `action`
//! the app is approved or revoked, 204; without it a new key pair is
//! generated and the attributes and callback URL are replaced).

use crate::error::{ApiError, ApiResult};
use crate::path::check_org;
use crate::resources::apps::attributes;
use crate::resources::{consumers, new_key, view};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use bytes::Bytes;
use gw_domain::entities::App;
use serde::Deserialize;
use serde_json::Value;

type OneApp = Path<(String, String, String)>;

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Action {
    action: Option<String>,
}

/// A new key for the body's API products that no key of the app has yet;
/// none when there are none.
async fn key_for_new_products(s: &MgmtState, app: &mut App, body: &Value) -> ApiResult<()> {
    let held = |name: &String| {
        let mut products = app.credentials.iter().flat_map(|c| c.api_products.iter());
        products.any(|p| &p.apiproduct == name)
    };
    let wanted = new_key::names(&body["apiProducts"]);
    let new: Vec<String> = wanted.into_iter().filter(|n| !held(n)).collect();
    if !new.is_empty() {
        add_key(s, app, &new, body).await?;
    }
    Ok(())
}

async fn add_key(s: &MgmtState, app: &mut App, products: &[String], body: &Value) -> ApiResult<()> {
    let expires = new_key::number(&body["keyExpiresIn"]);
    let mut credential = new_key::credential(s.now_millis(), None, None, expires);
    credential.api_products = new_key::products(s, products).await?;
    app.credentials.push(credential);
    Ok(())
}

fn unchangeable(app: &App, body: &Value) -> ApiResult<()> {
    if body["name"].as_str().is_some_and(|n| n != app.name) {
        return Err(ApiError::invalid("the name of an app cannot be changed"));
    }
    if body.get("scopes").is_some() {
        let (mut asked, mut held) = (new_key::names(&body["scopes"]), app.scopes.clone());
        asked.sort();
        held.sort();
        if asked != held {
            let message = "the scopes of an app are changed with replaceDeveloperAppKey";
            return Err(ApiError::invalid(message));
        }
    }
    Ok(())
}

pub async fn update(
    State(s): State<MgmtState>,
    Path((o, d, a)): OneApp,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let (_, mut current) = consumers::app(&s, &d, &a).await?;
    let app = &mut current.body;
    unchangeable(app, &body)?;
    if let Some(url) = body["callbackUrl"].as_str() {
        app.callback_url = url.to_string();
    }
    if let Some(family) = body["appFamily"].as_str() {
        app.app_family = family.to_string();
    }
    app.attributes = attributes(&body);
    key_for_new_products(&s, app, &body).await?;
    app.last_modified_at = s.now_millis();
    consumers::save_app(&s, app, Some(current.version)).await?;
    Ok(Json(view::app(&current.body)))
}

pub async fn post(
    State(s): State<MgmtState>,
    Path((o, d, a)): OneApp,
    Query(q): Query<Action>,
    body: Bytes,
) -> ApiResult<Response> {
    check_org(&s, &o)?;
    let (_, mut current) = consumers::app(&s, &d, &a).await?;
    if let Some(action) = &q.action {
        current.body.status = consumers::status_for(action)?.to_string();
        consumers::save_app(&s, &current.body, Some(current.version)).await?;
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let body: Value = serde_json::from_slice(&body)
        .map_err(|e| ApiError::invalid(format!("the body is not a DeveloperApp: {e}")))?;
    let app = &mut current.body;
    unchangeable(app, &body)?;
    add_key(&s, app, &new_key::names(&body["apiProducts"]), &body).await?;
    app.attributes = attributes(&body);
    app.callback_url = body["callbackUrl"].as_str().unwrap_or_default().to_string();
    app.last_modified_at = s.now_millis();
    consumers::save_app(&s, app, Some(current.version)).await?;
    Ok(Json(view::app(&current.body)).into_response())
}
