//! `appgroups/{group}/apps/{app}/keys`: create (starts approved, no API
//! products), get, `updateAppGroupAppKey` (`action`, `apiProducts`
//! appended, `appGroupAppKey.scopes` and `.attributes` replaced), delete;
//! and `.../apiproducts/{product}`: approve or revoke (`{}`), remove.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, org};
use crate::resources::app_group_store::{app_mut, edit};
use crate::resources::{consumers, new_key, view};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use gw_domain::entities::{Attribute, Credential};
use serde::Deserialize;
use serde_json::{json, Value};

type OneKey = Path<(String, String, String, String)>;

/// Change one key of a group's app and write the group back.
async fn edit_key(
    s: &MgmtState,
    (o, g, a, k): &(String, String, String, String),
    change: impl FnOnce(&mut Credential) -> ApiResult<()>,
) -> ApiResult<Credential> {
    check_org(s, o)?;
    edit(s, g, |group| {
        let app = app_mut(group, a)?;
        let key = app.credentials.iter_mut().find(|c| &c.consumer_key == k);
        let key = key.ok_or_else(|| ApiError::not_found(format!("key {k}")))?;
        change(key)?;
        Ok(key.clone())
    })
    .await
}

async fn create(
    State(s): State<MgmtState>,
    Path((o, g, a)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let seconds = new_key::number(&body["expiresInSeconds"]);
    let millis = if seconds > 0 { seconds * 1000 } else { -1 };
    let key = new_key::credential(
        s.now_millis(),
        body["consumerKey"].as_str(),
        body["consumerSecret"].as_str(),
        millis,
    );
    let allowed = |t: &str| {
        !t.is_empty()
            && t.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    };
    if !allowed(&key.consumer_key) || !allowed(&key.consumer_secret) {
        return Err(ApiError::invalid(
            "a consumer key and secret hold letters, numbers, `_` and `-` only",
        ));
    }
    let shown = view::credential(&key);
    edit(&s, &g, |group| {
        let taken = group
            .apps
            .iter()
            .flat_map(|x| x.credentials.iter())
            .any(|c| c.consumer_key == key.consumer_key);
        if taken {
            return Err(ApiError::exists(format!("key {}", key.consumer_key)));
        }
        app_mut(group, &a)?.credentials.push(key);
        Ok(())
    })
    .await?;
    Ok(Json(shown))
}

async fn one(State(s): State<MgmtState>, Path(p): OneKey) -> ApiResult<Json<Value>> {
    Ok(Json(view::credential(&edit_key(&s, &p, |_| Ok(())).await?)))
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct KeyUpdate {
    action: Option<String>,
    app_group_app_key: Option<Value>,
    api_products: Vec<String>,
}

async fn update(
    State(s): State<MgmtState>,
    Path(p): OneKey,
    Json(body): Json<KeyUpdate>,
) -> ApiResult<Json<Value>> {
    let status = body
        .action
        .as_deref()
        .map(consumers::status_for)
        .transpose()?;
    let added = new_key::products(&s, &body.api_products).await?;
    let amended = body.app_group_app_key.unwrap_or_default();
    let edited = edit_key(&s, &p, |key| {
        if let Some(status) = status {
            key.status = status.to_string();
        }
        for product in added {
            if !key
                .api_products
                .iter()
                .any(|e| e.apiproduct == product.apiproduct)
            {
                key.api_products.push(product);
            }
        }
        if amended.get("scopes").is_some() {
            key.scopes = new_key::names(&amended["scopes"]);
        }
        if let Some(given) = amended.get("attributes") {
            key.attributes =
                serde_json::from_value::<Vec<Attribute>>(given.clone()).unwrap_or_default();
        }
        Ok(())
    });
    Ok(Json(view::credential(&edited.await?)))
}

async fn delete(State(s): State<MgmtState>, Path((o, g, a, k)): OneKey) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let removed = edit(&s, &g, |group| {
        let app = app_mut(group, &a)?;
        let index = app.credentials.iter().position(|c| c.consumer_key == k);
        Ok(app
            .credentials
            .remove(index.ok_or_else(|| ApiError::not_found(format!("key {k}")))?))
    });
    Ok(Json(view::credential(&removed.await?)))
}

type OneProduct = Path<(String, String, String, String, String)>;

#[derive(Deserialize, Default)]
#[serde(default)]
struct Action {
    action: String,
}

async fn product_status(
    State(s): State<MgmtState>,
    Path((o, g, a, k, p)): OneProduct,
    Query(q): Query<Action>,
) -> ApiResult<Json<Value>> {
    let status = consumers::status_for(&q.action)?;
    edit_key(&s, &(o, g, a, k), |key| {
        let found = key.api_products.iter_mut().find(|r| r.apiproduct == p);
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
    Path((o, g, a, k, p)): OneProduct,
) -> ApiResult<Json<Value>> {
    let target = (o, g, a, k);
    let edited = edit_key(&s, &target, |key| {
        let before = key.api_products.len();
        key.api_products.retain(|r| r.apiproduct != p);
        match key.api_products.len() == before {
            true => Err(ApiError::not_found(format!("API product {p} of the key"))),
            false => Ok(()),
        }
    });
    Ok(Json(view::credential(&edited.await?)))
}

pub fn routes() -> Router<MgmtState> {
    let keys = "/appgroups/{group}/apps/{app}/keys";
    Router::new()
        .route(&org(keys), post(create))
        .route(
            &org(&format!("{keys}/{{key}}")),
            get(one).post(update).delete(delete),
        )
        .route(
            &org(&format!("{keys}/{{key}}/apiproducts/{{product}}")),
            post(product_status).delete(remove_product),
        )
}
