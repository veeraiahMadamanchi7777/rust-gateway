//! `updateDeveloperAppKey` (POST: with `action` the key is approved or
//! revoked; otherwise the body's API products are added, its attributes
//! replace the key's and its scopes are set) and `replaceDeveloperAppKey`
//! (PUT: the key's scopes are replaced). Both return the key.

use crate::error::ApiResult;
use crate::resources::app_keys::{edit_key, Action, OneKey};
use crate::resources::{consumers, new_key, view};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::Json;
use bytes::Bytes;
use gw_domain::entities::{Attribute, Credential, ProductRef};
use serde_json::Value;

fn body_of(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap_or_default()
}

fn add_products(key: &mut Credential, added: Vec<ProductRef>) {
    for product in added {
        let held = key
            .api_products
            .iter()
            .any(|e| e.apiproduct == product.apiproduct);
        if !held {
            key.api_products.push(product);
        }
    }
}

pub async fn update(
    State(s): State<MgmtState>,
    Path(p): OneKey,
    Query(q): Query<Action>,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    if !q.action.is_empty() {
        let status = consumers::status_for(&q.action)?;
        let edited = edit_key(&s, &p, |c| {
            c.status = status.to_string();
            Ok(())
        });
        return Ok(Json(view::credential(&edited.await?)));
    }
    let body = body_of(&body);
    let added = new_key::products(&s, &new_key::names(&body["apiProducts"])).await?;
    let attributes: Option<Vec<Attribute>> = body
        .get("attributes")
        .map(|given| serde_json::from_value(given.clone()).unwrap_or_default());
    let edited = edit_key(&s, &p, |c| {
        add_products(c, added);
        if let Some(attributes) = attributes {
            c.attributes = attributes;
        }
        if body.get("scopes").is_some() {
            c.scopes = new_key::names(&body["scopes"]);
        }
        Ok(())
    });
    Ok(Json(view::credential(&edited.await?)))
}

pub async fn replace(
    State(s): State<MgmtState>,
    Path(p): OneKey,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let scopes = new_key::names(&body["scopes"]);
    let edited = edit_key(&s, &p, |c| {
        c.scopes = scopes;
        Ok(())
    });
    Ok(Json(view::credential(&edited.await?)))
}
