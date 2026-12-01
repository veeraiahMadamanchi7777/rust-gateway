//! `environments/{env}/keystores/{keystore}/aliases`: create, get, list
//! and delete. The aliases are kept inside the keystore record.

use super::alias_form::{self, AliasQuery};
use super::alias_info;
use super::keystores::{load, record_key};
use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, env};
use crate::records;
use crate::state::MgmtState;
use axum::extract::{Path, Query, Request, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_domain::entities::{Keystore, KeystoreAlias};
use serde_json::Value;

pub type InStore = Path<(String, String, String)>;
pub type OneAlias = Path<(String, String, String, String)>;

async fn create(
    State(s): State<MgmtState>,
    Path((o, e, k)): InStore,
    Query(query): Query<AliasQuery>,
    request: Request,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let name = query.alias_name()?;
    let mut keystore = load(&s, &e, &k).await?;
    if keystore.body.alias(&name).is_some() {
        return Err(ApiError::exists(format!("alias {name}")));
    }
    let alias = alias_form::read(name, request, query.checks()?).await?;
    keystore.body.aliases.push(alias.clone());
    let key = record_key(&s, &e, &k);
    records::update(s.entities.as_ref(), &key, &keystore.body, keystore.version).await?;
    Ok(Json(alias_info::shown(&alias)))
}

/// The keystore and the named alias in it, or 404.
pub async fn find(
    s: &MgmtState,
    e: &str,
    k: &str,
    a: &str,
) -> ApiResult<(Keystore, u64, KeystoreAlias)> {
    let keystore = load(s, e, k).await?;
    let alias = keystore.body.alias(a).cloned();
    let alias = alias.ok_or_else(|| ApiError::not_found(format!("alias {a}")))?;
    Ok((keystore.body, keystore.version, alias))
}

async fn one(State(s): State<MgmtState>, Path((o, e, k, a)): OneAlias) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let (_, _, alias) = find(&s, &e, &k, &a).await?;
    Ok(Json(alias_info::shown(&alias)))
}

async fn list(
    State(s): State<MgmtState>,
    Path((o, e, k)): InStore,
) -> ApiResult<Json<Vec<String>>> {
    check_org(&s, &o)?;
    let keystore = load(&s, &e, &k).await?.body;
    Ok(Json(
        keystore.aliases.into_iter().map(|a| a.alias).collect(),
    ))
}

async fn delete(
    State(s): State<MgmtState>,
    Path((o, e, k, a)): OneAlias,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let (mut keystore, version, alias) = find(&s, &e, &k, &a).await?;
    keystore.aliases.retain(|x| x.alias != a);
    let key = record_key(&s, &e, &k);
    records::update(s.entities.as_ref(), &key, &keystore, version).await?;
    Ok(Json(alias_info::shown(&alias)))
}

pub fn routes() -> Router<MgmtState> {
    let one_alias = get(one).delete(delete).put(super::alias_cert::update);
    Router::new()
        .route(
            &env("/keystores/{keystore}/aliases"),
            get(list).post(create),
        )
        .route(&env("/keystores/{keystore}/aliases/{alias}"), one_alias)
        .route(
            &env("/keystores/{keystore}/aliases/{alias}/certificate"),
            get(super::alias_cert::certificate),
        )
        .route(
            &env("/keystores/{keystore}/aliases/{alias}/csr"),
            get(super::alias_cert::csr),
        )
}
