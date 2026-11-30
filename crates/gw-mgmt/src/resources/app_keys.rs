//! `developers/{d}/apps/{app}/keys`: create (import) a key, read and
//! delete it, approve or revoke it, add API products to it, and approve,
//! revoke or remove one product of it.

use super::{consumers, new_key};
use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, org};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use gw_kit::entities::{App, Credential};
use serde::Deserialize;
use serde_json::{json, Value};

type OneKey = Path<(String, String, String, String)>;
type OneProduct = Path<(String, String, String, String, String)>;

#[derive(Deserialize, Default)]
#[serde(default)]
struct Action {
    action: String,
}

/// Change one key of an app and write the app back.
async fn edit_key(
    s: &MgmtState,
    (o, d, a, k): &(String, String, String, String),
    change: impl FnOnce(&mut Credential) -> ApiResult<()>,
) -> ApiResult<Credential> {
    check_org(s, o)?;
    let (_, mut current) = consumers::app(s, d, a).await?;
    let found = current
        .body
        .credentials
        .iter_mut()
        .find(|c| &c.consumer_key == k);
    let credential = found.ok_or_else(|| ApiError::not_found(format!("key {k}")))?;
    change(credential)?;
    let edited = credential.clone();
    consumers::save_app(s, &current.body, Some(current.version)).await?;
    Ok(edited)
}

async fn create(
    State(s): State<MgmtState>,
    Path((o, d, a)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Credential>> {
    check_org(&s, &o)?;
    let (_, mut current) = consumers::app(&s, &d, &a).await?;
    let seconds = new_key::number(&body["expiresInSeconds"]);
    let millis = if seconds > 0 { seconds * 1000 } else { -1 };
    let credential = new_key::credential(
        body["consumerKey"].as_str(),
        body["consumerSecret"].as_str(),
        millis,
    );
    if gw_kit::entities::find_key(s.entities.as_ref(), &o, &credential.consumer_key)
        .await?
        .is_some()
    {
        return Err(ApiError::exists(format!("key {}", credential.consumer_key)));
    }
    current.body.credentials.push(credential.clone());
    consumers::save_app(&s, &current.body, Some(current.version)).await?;
    Ok(Json(credential))
}

async fn one(State(s): State<MgmtState>, Path(p): OneKey) -> ApiResult<Json<Credential>> {
    Ok(Json(edit_key(&s, &p, |_| Ok(())).await?))
}

/// With `action`: approve or revoke the key. Otherwise the body's
/// `apiProducts` are added to the key (updateDeveloperAppKey).
async fn update(
    State(s): State<MgmtState>,
    Path(p): OneKey,
    Query(q): Query<Action>,
    body: Option<Json<Value>>,
) -> ApiResult<Response> {
    if !q.action.is_empty() {
        let status = consumers::status_for(&q.action)?;
        edit_key(&s, &p, |c| {
            c.status = status.to_string();
            Ok(())
        })
        .await?;
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let body = body.map(|b| b.0).unwrap_or_default();
    let added = new_key::products(&s, &new_key::names(&body["apiProducts"])).await?;
    let edited = edit_key(&s, &p, |c| {
        for product in added {
            if !c
                .api_products
                .iter()
                .any(|e| e.apiproduct == product.apiproduct)
            {
                c.api_products.push(product);
            }
        }
        Ok(())
    });
    Ok(Json(edited.await?).into_response())
}

async fn delete(
    State(s): State<MgmtState>,
    Path((o, d, a, k)): OneKey,
) -> ApiResult<Json<Credential>> {
    check_org(&s, &o)?;
    let (_, mut current) = consumers::app(&s, &d, &a).await?;
    let app: &mut App = &mut current.body;
    let index = app.credentials.iter().position(|c| c.consumer_key == k);
    let removed = app
        .credentials
        .remove(index.ok_or_else(|| ApiError::not_found(format!("key {k}")))?);
    consumers::save_app(&s, app, Some(current.version)).await?;
    Ok(Json(removed))
}

async fn product_status(
    State(s): State<MgmtState>,
    Path((o, d, a, k, p)): OneProduct,
    Query(q): Query<Action>,
) -> ApiResult<Json<Value>> {
    let status = consumers::status_for(&q.action)?;
    edit_key(&s, &(o, d, a, k), |c| {
        let found = c.api_products.iter_mut().find(|r| r.apiproduct == p);
        found
            .ok_or_else(|| ApiError::not_found(format!("API product {p} of the key")))?
            .status = status.into();
        Ok(())
    })
    .await?;
    Ok(Json(json!({})))
}

async fn remove_product(
    State(s): State<MgmtState>,
    Path((o, d, a, k, p)): OneProduct,
) -> ApiResult<Json<Credential>> {
    let target = (o, d, a, k);
    let edited = edit_key(&s, &target, |c| {
        let before = c.api_products.len();
        c.api_products.retain(|r| r.apiproduct != p);
        match c.api_products.len() == before {
            true => Err(ApiError::not_found(format!("API product {p} of the key"))),
            false => Ok(()),
        }
    });
    Ok(Json(edited.await?))
}

pub fn routes() -> Router<MgmtState> {
    let keys = "/developers/{developer}/apps/{app}/keys";
    Router::new()
        .route(&org(keys), post(create))
        .route(&org(&format!("{keys}/create")), post(create))
        .route(
            &org(&format!("{keys}/{{key}}")),
            get(one).post(update).delete(delete),
        )
        .route(
            &org(&format!("{keys}/{{key}}/apiproducts/{{product}}")),
            post(product_status).delete(remove_product),
        )
}
