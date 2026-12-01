//! `gatewaytokens`: named management tokens with a role (gateway-only).
//! The record keeps a SHA-256 of the token, never the token: its value
//! is in the reply to the create call and nowhere else.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, org};
use crate::records;
use crate::roles::Role;
use crate::state::MgmtState;
use crate::{ids, token_hash};
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::{now_millis, org_key};
use gw_core::ports::{EntityKind, Scope};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The `EntityKind::MgmtToken` record, named after the token.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TokenRecord {
    pub name: String,
    pub role: String,
    /// Lower-case hex SHA-256 of the token.
    pub token_hash: String,
    pub created_at: String,
}

impl TokenRecord {
    fn shown(&self) -> Value {
        json!({"name": self.name, "role": self.role, "createdAt": self.created_at})
    }
}

pub async fn all(state: &MgmtState) -> ApiResult<Vec<TokenRecord>> {
    let (store, o) = (state.entities.as_ref(), &state.organization);
    records::list(store, o, &Scope::Organization, EntityKind::MgmtToken).await
}

async fn create(
    State(s): State<MgmtState>,
    Path(o): Path<String>,
    Json(body): Json<TokenRecord>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    if body.name.is_empty() {
        return Err(ApiError::invalid("a token needs a name"));
    }
    if Role::parse(&body.role).is_none() {
        let message = format!(
            "unknown role `{}`: use read-only, deployer or admin",
            body.role
        );
        return Err(ApiError::invalid(message));
    }
    let token = ids::random(40);
    let record = TokenRecord {
        token_hash: token_hash::of(&token),
        created_at: now_millis(),
        ..body
    };
    let key = org_key(&o, EntityKind::MgmtToken, &record.name);
    records::create(s.entities.as_ref(), &key, &record).await?;
    let mut shown = record.shown();
    shown["token"] = json!(token);
    Ok(Json(shown))
}

async fn list(State(s): State<MgmtState>, Path(o): Path<String>) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let shown: Vec<Value> = all(&s).await?.iter().map(TokenRecord::shown).collect();
    Ok(Json(json!({ "tokens": shown })))
}

async fn one(
    State(s): State<MgmtState>,
    Path((o, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let key = org_key(&o, EntityKind::MgmtToken, &name);
    let found = records::get::<TokenRecord>(s.entities.as_ref(), &key).await?;
    Ok(Json(found.body.shown()))
}

async fn remove(
    State(s): State<MgmtState>,
    Path((o, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let key = org_key(&o, EntityKind::MgmtToken, &name);
    let found = records::get::<TokenRecord>(s.entities.as_ref(), &key).await?;
    records::delete(s.entities.as_ref(), &key).await?;
    Ok(Json(found.body.shown()))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&org("/gatewaytokens"), get(list).post(create))
        .route(&org("/gatewaytokens/{name}"), get(one).delete(remove))
}
