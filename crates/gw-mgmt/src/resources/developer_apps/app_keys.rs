//! `developers/{d}/apps/{app}/keys`: create (import) a key, read and
//! delete it, approve or revoke it, add API products to it, and approve,
//! revoke or remove one product of it.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, org};
use crate::resources::{consumers, new_key, view};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use gw_domain::entities::{App, Credential};
use serde::Deserialize;
use serde_json::{json, Value};

pub type OneKey = Path<(String, String, String, String)>;
type OneProduct = Path<(String, String, String, String, String)>;

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Action {
    pub action: String,
}

/// "Letters, numbers, underscores, and hyphens."
fn valid_key(text: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    !text.is_empty() && text.chars().all(allowed)
}

/// Change one key of an app and write the app back.
pub async fn edit_key(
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
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let (_, mut current) = consumers::app(&s, &d, &a).await?;
    let seconds = new_key::number(&body["expiresInSeconds"]);
    let millis = if seconds > 0 { seconds * 1000 } else { -1 };
    let credential = new_key::credential(
        s.now_millis(),
        body["consumerKey"].as_str(),
        body["consumerSecret"].as_str(),
        millis,
    );
    let pair = [&credential.consumer_key, &credential.consumer_secret];
    if !pair.iter().all(|t| valid_key(t)) {
        let message = "a consumer key and secret hold letters, numbers, `_` and `-` only";
        return Err(ApiError::invalid(message));
    }
    if gw_domain::entities::find_key(s.entities.as_ref(), &o, &credential.consumer_key)
        .await?
        .is_some()
    {
        return Err(ApiError::exists(format!("key {}", credential.consumer_key)));
    }
    current.body.credentials.push(credential.clone());
    consumers::save_app(&s, &current.body, Some(current.version)).await?;
    Ok(Json(view::credential(&credential)))
}

async fn one(State(s): State<MgmtState>, Path(p): OneKey) -> ApiResult<Json<Value>> {
    Ok(Json(view::credential(&edit_key(&s, &p, |_| Ok(())).await?)))
}

async fn delete(State(s): State<MgmtState>, Path((o, d, a, k)): OneKey) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let (_, mut current) = consumers::app(&s, &d, &a).await?;
    let app: &mut App = &mut current.body;
    let index = app.credentials.iter().position(|c| c.consumer_key == k);
    let removed = app
        .credentials
        .remove(index.ok_or_else(|| ApiError::not_found(format!("key {k}")))?);
    consumers::save_app(&s, app, Some(current.version)).await?;
    Ok(Json(view::credential(&removed)))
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
) -> ApiResult<Json<Value>> {
    let target = (o, d, a, k);
    let edited = edit_key(&s, &target, |c| {
        let before = c.api_products.len();
        c.api_products.retain(|r| r.apiproduct != p);
        match c.api_products.len() == before {
            true => Err(ApiError::not_found(format!("API product {p} of the key"))),
            false => Ok(()),
        }
    });
    Ok(Json(view::credential(&edited.await?)))
}

pub fn routes() -> Router<MgmtState> {
    let keys = "/developers/{developer}/apps/{app}/keys";
    Router::new()
        .route(&org(keys), post(create))
        .route(&org(&format!("{keys}/create")), post(create))
        .route(
            &org(&format!("{keys}/{{key}}")),
            get(one)
                .post(crate::resources::app_key_update::update)
                .put(crate::resources::app_key_update::replace)
                .delete(delete),
        )
        .route(
            &org(&format!("{keys}/{{key}}/apiproducts/{{product}}")),
            post(product_status).delete(remove_product),
        )
}
