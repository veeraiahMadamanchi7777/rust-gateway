//! `environments/{env}/caches`: list and delete, the two methods Apigee X
//! has. A cache is a `<CacheResource>` named by a cache policy of a proxy
//! or shared flow deployed in the environment; deleting it removes its
//! entries.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, env};
use crate::resources::environments;
use crate::state::MgmtState;
use axum::extract::{Path, State};
use axum::routing::{delete, get};
use axum::{Json, Router};
use gw_bundle::Role;
use gw_control::records::Deployment;
use gw_control::StoreLoader;
use gw_core::ports::{EntityKind, Scope};
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// The cache names of the bundles deployed in `env`, sorted.
async fn names(s: &MgmtState, env: &str) -> ApiResult<BTreeSet<String>> {
    let loader = StoreLoader::new(&s.organization, s.entities.clone(), s.blobs.clone());
    let scope = Scope::Environment(env.to_string());
    let deployed = s
        .entities
        .list(&s.organization, &scope, EntityKind::Deployment)
        .await?;
    let mut found = BTreeSet::new();
    for record in deployed {
        let Some((kind, name)) = Deployment::parse_name(&record.key.name) else {
            continue;
        };
        let Ok(deployment) = serde_json::from_value::<Deployment>(record.body) else {
            continue;
        };
        let bundle = loader.revision(kind, name, &deployment.revision).await;
        let bundle = bundle.map_err(|e| ApiError::invalid(format!("{name}: {e}")))?;
        let policies = bundle.documents.iter().filter(|d| d.role == Role::Policy);
        found.extend(
            policies.filter_map(|d| d.element.child_text("CacheResource").map(str::to_string)),
        );
    }
    Ok(found)
}

async fn list(
    State(s): State<MgmtState>,
    Path((o, e)): Path<(String, String)>,
) -> ApiResult<Json<Vec<String>>> {
    check_org(&s, &o)?;
    environments::require(&s, &e).await?;
    Ok(Json(names(&s, &e).await?.into_iter().collect()))
}

async fn remove(
    State(s): State<MgmtState>,
    Path((o, e, n)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    environments::require(&s, &e).await?;
    if !names(&s, &e).await?.contains(&n) {
        return Err(ApiError::not_found(format!("cache {n}")));
    }
    if let Some(cache) = &s.cache {
        // As `gw_kit::CacheKeyBuilder` keys the entries of a named cache.
        let whole = format!("{o}__{e}__cache:{n}");
        cache.remove(&whole).await?;
        cache.remove_prefix(&format!("{whole}__")).await?;
    }
    Ok(Json(json!({})))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&env("/caches"), get(list))
        .route(&env("/caches/{cache}"), delete(remove))
}
