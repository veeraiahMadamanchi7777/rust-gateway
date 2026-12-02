//! `keyvaluemaps` at organization, environment and proxy scope.

use crate::error::{ApiError, ApiResult};
use crate::records;
use crate::resources::kvm_scope::{self, map_key, Map, Params};
use crate::state::MgmtState;
use axum::extract::{Path, State};
use axum::routing::{delete, get};
use axum::{Json, Router};
use gw_core::ports::{EntityKey, EntityKind};
use serde_json::{json, Value};

async fn create(
    State(s): State<MgmtState>,
    Path(p): Path<Params>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let scope = kvm_scope::scope(&s, &p)?;
    let name = body["name"].as_str().filter(|n| !n.is_empty());
    let name = name.ok_or_else(|| ApiError::invalid("a key value map needs a name"))?;
    if let gw_core::ports::Scope::Environment(env) = &scope {
        crate::resources::environments::require(&s, env).await?;
    }
    let map = Map {
        name: name.into(),
        encrypted: true,
        entry: Vec::new(),
    };
    let key = EntityKey::new(&s.organization, scope, EntityKind::KeyValueMap, name);
    records::create(s.entities.as_ref(), &key, &map).await?;
    Ok(Json(json!({ "name": map.name, "encrypted": true })))
}

async fn list(State(s): State<MgmtState>, Path(p): Path<Params>) -> ApiResult<Json<Vec<String>>> {
    let scope = kvm_scope::scope(&s, &p)?;
    let maps: Vec<Map> = records::list(
        s.entities.as_ref(),
        &s.organization,
        &scope,
        EntityKind::KeyValueMap,
    )
    .await?;
    let names = maps.into_iter().map(|m| m.name);
    // Maps of `<Scope>policy</Scope>` are named `<map>.rev<n>`; not shown.
    Ok(Json(names.filter(|n| !n.contains(".rev")).collect()))
}

async fn remove(State(s): State<MgmtState>, Path(p): Path<Params>) -> ApiResult<Json<Value>> {
    let key = map_key(&s, &p)?;
    records::get::<Map>(s.entities.as_ref(), &key).await?;
    records::delete(s.entities.as_ref(), &key).await?;
    s.forget_map(&key).await?;
    Ok(Json(json!({ "name": key.name, "encrypted": true })))
}

pub fn routes() -> Router<MgmtState> {
    let mut router = Router::new();
    for prefix in kvm_scope::prefixes() {
        router = router
            .route(&prefix, get(list).post(create))
            .route(&format!("{prefix}/{{map}}"), delete(remove));
    }
    router
}
