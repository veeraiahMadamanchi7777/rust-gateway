//! `appgroups/{group}/apps`: create (a key for its API products), get,
//! list (`pageSize`, `pageToken`), update (PUT: the name cannot change,
//! the attributes are replaced, new API products get a new key;
//! `action=approve|revoke`) and delete.

use crate::error::{ApiError, ApiResult};
use crate::ids;
use crate::page_token::PageToken;
use crate::path::{check_org, org};
use crate::resources::app_group_store::{app_mut, app_view, edit, load, GroupApp};
use crate::resources::{apps::attributes, consumers, new_key};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use bytes::Bytes;
use serde::Deserialize;
use serde_json::Value;

type OneApp = Path<(String, String, String)>;

async fn new_credential(
    s: &MgmtState,
    products: &[String],
    body: &Value,
) -> ApiResult<gw_domain::entities::Credential> {
    let mut credential = new_key::credential(
        s.now_millis(),
        None,
        None,
        new_key::number(&body["keyExpiresIn"]),
    );
    credential.api_products = new_key::products(s, products).await?;
    Ok(credential)
}

async fn create(
    State(s): State<MgmtState>,
    Path((o, g)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let name = body["name"].as_str().filter(|n| !n.is_empty());
    let name = name
        .ok_or_else(|| ApiError::invalid("an app needs a name"))?
        .to_string();
    let credential = new_credential(&s, &new_key::names(&body["apiProducts"]), &body).await?;
    let now = s.now_millis();
    let app = GroupApp {
        app_id: ids::uuid(),
        name: name.clone(),
        app_group: g.clone(),
        status: "approved".into(),
        callback_url: body["callbackUrl"].as_str().unwrap_or_default().to_string(),
        attributes: attributes(&body),
        scopes: new_key::names(&body["scopes"]),
        credentials: vec![credential],
        created_at: now,
        last_modified_at: now,
    };
    let shown = app_view(&app);
    edit(&s, &g, |group| {
        match group.apps.iter().any(|a| a.name == name) {
            true => Err(ApiError::exists(format!("app {name}"))),
            false => {
                group.apps.push(app);
                Ok(())
            }
        }
    })
    .await?;
    Ok(Json(shown))
}

async fn one(State(s): State<MgmtState>, Path((o, g, a)): OneApp) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let mut group = load(&s, &g).await?.body;
    Ok(Json(app_view(app_mut(&mut group, &a)?)))
}

async fn list(
    State(s): State<MgmtState>,
    Path((o, g)): Path<(String, String)>,
    Query(paging): Query<PageToken>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let apps = load(&s, &g).await?.body.apps;
    Ok(Json(
        paging
            .page(apps, |a| a.name.as_str(), 1000)?
            .shown("appGroupApps", |a| app_view(&a)),
    ))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Action {
    action: Option<String>,
}

/// A new key for the body's API products that the app's keys lack.
async fn key_for_new(
    s: &MgmtState,
    g: &str,
    a: &str,
    body: &Value,
) -> ApiResult<Option<gw_domain::entities::Credential>> {
    let mut group = load(s, g).await?.body;
    let app = app_mut(&mut group, a)?;
    let held = app.credentials.iter().flat_map(|c| c.api_products.iter());
    let held: Vec<String> = held.map(|p| p.apiproduct.clone()).collect();
    let asked = new_key::names(&body["apiProducts"]).into_iter();
    let new: Vec<String> = asked.filter(|p| !held.contains(p)).collect();
    match new.is_empty() {
        true => Ok(None),
        false => Ok(Some(new_credential(s, &new, body).await?)),
    }
}

async fn set_status(s: &MgmtState, g: &str, a: &str, action: &str) -> ApiResult<Value> {
    let status = consumers::status_for(action)?;
    edit(s, g, |group| {
        let app = app_mut(group, a)?;
        app.status = status.to_string();
        Ok(app_view(app))
    })
    .await
}

async fn update(
    State(s): State<MgmtState>,
    Path((o, g, a)): OneApp,
    Query(q): Query<Action>,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    if let Some(action) = &q.action {
        return Ok(Json(set_status(&s, &g, &a, action).await?));
    }
    let body: Value = serde_json::from_slice(&body)
        .map_err(|e| ApiError::invalid(format!("not an AppGroupApp: {e}")))?;
    if body["name"].as_str().is_some_and(|n| n != a) {
        return Err(ApiError::invalid("the name of an app cannot be changed"));
    }
    let added = key_for_new(&s, &g, &a, &body).await?;
    let shown = edit(&s, &g, |group| {
        let app = app_mut(group, &a)?;
        app.attributes = attributes(&body);
        if let Some(url) = body["callbackUrl"].as_str() {
            app.callback_url = url.to_string();
        }
        app.credentials.extend(added);
        app.last_modified_at = s.now_millis();
        Ok(app_view(app))
    });
    Ok(Json(shown.await?))
}

async fn delete(State(s): State<MgmtState>, Path((o, g, a)): OneApp) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let shown = edit(&s, &g, |group| {
        let index = group.apps.iter().position(|x| x.name == a);
        let index = index.ok_or_else(|| ApiError::not_found(format!("app {a}")))?;
        Ok(app_view(&group.apps.remove(index)))
    });
    Ok(Json(shown.await?))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&org("/appgroups/{group}/apps"), get(list).post(create))
        .route(
            &org("/appgroups/{group}/apps/{app}"),
            get(one).put(update).delete(delete),
        )
}
