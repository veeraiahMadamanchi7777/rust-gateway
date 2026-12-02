//! `environments/{env}/keystores/{keystore}/aliases`: create, get, list
//! and delete. The aliases are kept inside the keystore record.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, env};
use crate::records;
use crate::resources::alias_form::{self, AliasQuery, Format};
use crate::resources::alias_info;
use crate::resources::alias_self_signed;
use crate::resources::keystores::{load, record_key};
use crate::state::MgmtState;
use axum::extract::{Path, Query, Request, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_domain::entities::{Keystore, KeystoreAlias};
use serde_json::Value;

pub type InStore = Path<(String, String, String)>;
pub type OneAlias = Path<(String, String, String, String)>;

/// The request body, as bytes (at most 1 MiB).
async fn body(request: Request) -> ApiResult<axum::body::Bytes> {
    let read = axum::body::to_bytes(request.into_body(), 1 << 20).await;
    read.map_err(|e| ApiError::invalid(format!("could not read the body: {e}")))
}

async fn create(
    State(s): State<MgmtState>,
    Path((o, e, k)): InStore,
    Query(query): Query<AliasQuery>,
    request: Request,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let format = query.format()?;
    let name = match format {
        Format::KeyCertFile | Format::Pkcs12 => Some(query.alias_name()?),
        Format::SelfSigned => None,
    };
    let mut keystore = load(&s, &e, &k).await?;
    let taken = |name: &str| ApiError::exists(format!("alias {name}"));
    if let Some(name) = name.as_deref().filter(|n| keystore.body.alias(n).is_some()) {
        return Err(taken(name));
    }
    let now = s.now_millis() / 1000;
    let alias = match name {
        Some(name) => alias_form::read(name, request, &query, now).await?,
        None => alias_self_signed::make(&body(request).await?, query.alias.clone(), now)?,
    };
    if keystore.body.alias(&alias.alias).is_some() {
        return Err(taken(&alias.alias));
    }
    keystore.body.aliases.push(alias.clone());
    let key = record_key(&s, &e, &k);
    records::update(s.entities.as_ref(), &key, &keystore.body, keystore.version).await?;
    Ok(Json(alias_info::shown(&alias, s.now_millis() / 1000)))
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
    Ok(Json(alias_info::shown(&alias, s.now_millis() / 1000)))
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
    Ok(Json(alias_info::shown(&alias, s.now_millis() / 1000)))
}

pub fn routes() -> Router<MgmtState> {
    let one_alias = get(one)
        .delete(delete)
        .put(crate::resources::alias_cert::update);
    Router::new()
        .route(
            &env("/keystores/{keystore}/aliases"),
            get(list).post(create),
        )
        .route(&env("/keystores/{keystore}/aliases/{alias}"), one_alias)
        .route(
            &env("/keystores/{keystore}/aliases/{alias}/certificate"),
            get(crate::resources::alias_cert::certificate),
        )
        .route(
            &env("/keystores/{keystore}/aliases/{alias}/csr"),
            get(crate::resources::alias_cert::csr),
        )
}
