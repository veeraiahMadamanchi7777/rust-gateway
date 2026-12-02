//! Deployments listed at every level Apigee lists them, each answered as
//! a `ListDeploymentsResponse`: the organization and an environment (API
//! proxies, or shared flows with `sharedFlows=true`), an API proxy or
//! shared flow, one of them in an environment, and one revision.

use crate::error::ApiResult;
use crate::paging::flag;
use crate::path::{check_org, env, org};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::{BundleType, Deployment};
use gw_core::ports::{EntityKind, Scope};
use serde::Deserialize;
use serde_json::{json, Value};

/// Every deployment of `kind` in the environments named (all when none).
pub(crate) async fn deployments(
    s: &MgmtState,
    kind: BundleType,
    only: Option<&str>,
) -> ApiResult<Vec<(String, Deployment)>> {
    let envs = match only {
        Some(one) => vec![one.to_string()],
        None => crate::resources::environments::names(s).await?,
    };
    let mut found = Vec::new();
    for e in envs {
        let scope = Scope::Environment(e);
        let records = s
            .entities
            .list(&s.organization, &scope, EntityKind::Deployment)
            .await?;
        for record in records {
            let Some((of, name)) = Deployment::parse_name(&record.key.name) else {
                continue;
            };
            let Ok(deployment) = serde_json::from_value::<Deployment>(record.body) else {
                continue;
            };
            if of == kind {
                found.push((name.to_string(), deployment));
            }
        }
    }
    Ok(found)
}

fn shown(
    found: Vec<(String, Deployment)>,
    keep: impl Fn(&str, &Deployment) -> bool,
) -> Json<Value> {
    let kept: Vec<Deployment> = found
        .into_iter()
        .filter(|(n, d)| keep(n, d))
        .map(|(_, d)| d)
        .collect();
    Json(json!({ "deployments": kept }))
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Kinds {
    shared_flows: Option<String>,
}

impl Kinds {
    fn kind(&self) -> ApiResult<BundleType> {
        Ok(match flag(&self.shared_flows, "sharedFlows")? {
            true => BundleType::SharedFlow,
            false => BundleType::Proxy,
        })
    }
}

async fn of_org(
    State(s): State<MgmtState>,
    Path(o): Path<String>,
    Query(q): Query<Kinds>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    Ok(shown(deployments(&s, q.kind()?, None).await?, |_, _| true))
}

async fn of_env(
    State(s): State<MgmtState>,
    Path((o, e)): Path<(String, String)>,
    Query(q): Query<Kinds>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    crate::resources::environments::require(&s, &e).await?;
    Ok(shown(
        deployments(&s, q.kind()?, Some(&e)).await?,
        |_, _| true,
    ))
}

fn bundle_routes(kind: BundleType) -> Router<MgmtState> {
    let base = kind.collection();
    let of_bundle = move |State(s): State<MgmtState>, Path((o, n)): Path<(String, String)>| async move {
        check_org(&s, &o)?;
        ApiResult::Ok(shown(deployments(&s, kind, None).await?, |name, _| {
            name == n
        }))
    };
    let in_env = move |State(s): State<MgmtState>,
                       Path((o, e, n)): Path<(String, String, String)>| async move {
        check_org(&s, &o)?;
        ApiResult::Ok(shown(deployments(&s, kind, Some(&e)).await?, |name, _| {
            name == n
        }))
    };
    let of_revision = move |State(s): State<MgmtState>,
                            Path((o, n, r)): Path<(String, String, String)>| async move {
        check_org(&s, &o)?;
        let keep = |name: &str, d: &Deployment| name == n && d.revision == r;
        ApiResult::Ok(shown(deployments(&s, kind, None).await?, keep))
    };
    Router::new()
        .route(
            &org(&format!("/{base}/{{name}}/deployments")),
            get(of_bundle),
        )
        .route(&env(&format!("/{base}/{{name}}/deployments")), get(in_env))
        .route(
            &org(&format!("/{base}/{{name}}/revisions/{{rev}}/deployments")),
            get(of_revision),
        )
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&org("/deployments"), get(of_org))
        .route(&env("/deployments"), get(of_env))
        .merge(bundle_routes(BundleType::Proxy))
        .merge(bundle_routes(BundleType::SharedFlow))
}
