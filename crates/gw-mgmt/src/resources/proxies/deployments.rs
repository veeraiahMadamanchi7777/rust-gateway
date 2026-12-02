//! Deploy and undeploy revisions of API proxies and shared flows, and
//! get one deployment. The lists are in `deployment_lists.rs`.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, env};
use crate::records;
use crate::resources::{bundles, environments};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::post;
use axum::{Json, Router};
use gw_control::records::{env_key, BundleType, Deployment};
use gw_core::ports::EntityKind;
use serde::Deserialize;
use serde_json::{json, Value};

type Target = (String, String, String, String);

#[derive(Deserialize, Default)]
#[serde(default)]
struct DeployQuery {
    #[serde(rename = "override")]
    replace: bool,
}

async fn deploy(
    kind: BundleType,
    state: MgmtState,
    (o, e, name, rev): Target,
    query: DeployQuery,
) -> ApiResult<Json<Deployment>> {
    check_org(&state, &o)?;
    environments::require(&state, &e).await?;
    bundles::revision(&state, kind, &name, &rev).await?;
    let key = env_key(
        &o,
        &e,
        EntityKind::Deployment,
        &Deployment::record_name(kind, &name),
    );
    let store = state.entities.as_ref();
    let current = records::find::<Deployment>(store, &key).await?;
    if let Some(current) = &current {
        if current.body.revision != rev && !query.replace {
            let message = format!(
                "revision {} of {name} is already deployed to {e}; set override=true to replace it",
                current.body.revision
            );
            return Err(ApiError::invalid(message));
        }
    }
    if let Some(check) = &state.deploy_check {
        check
            .check(&e, kind, &name, &rev)
            .await
            .map_err(ApiError::invalid)?;
    }
    let record = Deployment {
        environment: e,
        api_proxy: name,
        revision: rev,
        deploy_start_time: state.now_text(),
        state: "READY".into(),
    };
    match current {
        Some(current) => records::update(store, &key, &record, current.version).await?,
        None => records::create(store, &key, &record).await?,
    };
    Ok(Json(record))
}

async fn find(
    kind: BundleType,
    state: &MgmtState,
    (o, e, name, rev): &Target,
) -> ApiResult<Deployment> {
    check_org(state, o)?;
    let key = env_key(
        o,
        e,
        EntityKind::Deployment,
        &Deployment::record_name(kind, name),
    );
    let found = records::find::<Deployment>(state.entities.as_ref(), &key).await?;
    let found = found.filter(|d| &d.body.revision == rev);
    let missing = || ApiError::not_found(format!("deployment of {name} revision {rev} in {e}"));
    Ok(found.ok_or_else(missing)?.body)
}

async fn undeploy(kind: BundleType, state: MgmtState, target: Target) -> ApiResult<Json<Value>> {
    find(kind, &state, &target).await?;
    let (o, e, name, _) = &target;
    let key = env_key(
        o,
        e,
        EntityKind::Deployment,
        &Deployment::record_name(kind, name),
    );
    records::delete(state.entities.as_ref(), &key).await?;
    Ok(Json(json!({})))
}

fn revision_routes(kind: BundleType) -> Router<MgmtState> {
    let path = env(&format!(
        "/{}/{{name}}/revisions/{{rev}}/deployments",
        kind.collection()
    ));
    let one = move |State(s): State<MgmtState>, Path(t): Path<Target>| async move {
        Ok::<_, ApiError>(Json(find(kind, &s, &t).await?))
    };
    Router::new().route(
        &path,
        post(move |State(s), Path(t), Query(q)| deploy(kind, s, t, q))
            .delete(move |State(s), Path(t)| undeploy(kind, s, t))
            .get(one),
    )
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .merge(revision_routes(BundleType::Proxy))
        .merge(revision_routes(BundleType::SharedFlow))
}
