//! `deployments:generateDeployChangeReport` and
//! `deployments:generateUndeployChangeReport`: what deploying or
//! undeploying an API proxy revision would do, without doing it (Apigee
//! `DeploymentChangeReport`). The routing analysis is in
//! `routing_report.rs`.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, env};
use crate::records;
use crate::resources::deployment_lists::deployments;
use crate::resources::{bundles, environments};
use crate::routing_report::{analyse, Placed, Routing};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::post;
use axum::{Json, Router};
use gw_control::records::{Attachment, BundleType};
use gw_core::ports::{EntityKind, Scope};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;

type Target = (String, String, String, String);

#[derive(Deserialize, Default)]
#[serde(default)]
struct ReportQuery {
    #[serde(rename = "override")]
    replace: bool,
}

/// The groups `env` is attached to, each with its environments. An
/// environment in no group is its own unnamed group.
async fn groups_of(state: &MgmtState, env: &str) -> ApiResult<Vec<(String, Vec<String>)>> {
    let (store, org) = (state.entities.as_ref(), &state.organization);
    let all: Vec<Attachment> = records::list(
        store,
        org,
        &Scope::Organization,
        EntityKind::EnvGroupAttachment,
    )
    .await?;
    let names: BTreeSet<&str> = all
        .iter()
        .filter(|a| a.environment == env)
        .map(|a| a.envgroup.as_str())
        .collect();
    if names.is_empty() {
        return Ok(vec![(String::new(), vec![env.to_string()])]);
    }
    let members = |g: &str| -> Vec<String> {
        let attached = all.iter().filter(|a| a.envgroup == g);
        attached.map(|a| a.environment.clone()).collect()
    };
    Ok(names
        .into_iter()
        .map(|g| (g.to_string(), members(g)))
        .collect())
}

/// The base paths of one revision placed in `env`.
async fn placed(state: &MgmtState, env: &str, name: &str, rev: &str) -> ApiResult<Vec<Placed>> {
    let revision = bundles::revision(state, BundleType::Proxy, name, rev).await?;
    let place = |basepath: &String| Placed {
        api_proxy: name.to_string(),
        revision: rev.to_string(),
        environment: env.to_string(),
        basepath: basepath.clone(),
    };
    Ok(revision.basepaths.iter().map(place).collect())
}

/// Every base path deployed in the environments named.
async fn deployed(state: &MgmtState, envs: &[String]) -> ApiResult<Vec<Placed>> {
    let mut found = Vec::new();
    for e in envs {
        for (name, d) in deployments(state, BundleType::Proxy, Some(e)).await? {
            found.extend(
                placed(state, e, &name, &d.revision)
                    .await
                    .unwrap_or_default(),
            );
        }
    }
    Ok(found)
}

/// Run the analysis in every group of `env`; `leaving` picks the
/// deployments the change removes.
async fn routing(
    state: &MgmtState,
    env: &str,
    arriving: &[Placed],
    leaving: impl Fn(&Placed) -> bool,
) -> ApiResult<Routing> {
    let mut all = Routing::default();
    for (group, envs) in groups_of(state, env).await? {
        let existing = deployed(state, &envs).await?;
        let gone: Vec<Placed> = existing.iter().filter(|p| leaving(p)).cloned().collect();
        let found = analyse(&group, &existing, &gone, arriving);
        all.changes.extend(found.changes);
        all.conflicts.extend(found.conflicts);
    }
    Ok(all)
}

fn report(violations: Vec<Value>, routing: Routing) -> Json<Value> {
    Json(json!({
        "validationErrors": { "violations": violations },
        "routingChanges": routing.changes,
        "routingConflicts": routing.conflicts,
    }))
}

/// Why the deploy call would refuse the deployment, as violations.
async fn violations(state: &MgmtState, target: &Target, replace: bool) -> ApiResult<Vec<Value>> {
    let (o, e, name, rev) = target;
    let subject = format!("organizations/{o}/environments/{e}/apis/{name}/revisions/{rev}");
    let violation = |description: String| json!({"type": "DEPLOYMENT", "subject": subject, "description": description});
    let mut found = Vec::new();
    let current = deployments(state, BundleType::Proxy, Some(e)).await?;
    let current = current
        .into_iter()
        .find(|(n, _)| n == name)
        .map(|(_, d)| d.revision);
    if let Some(current) = current.filter(|c| c != rev && !replace) {
        found.push(violation(format!(
            "revision {current} of {name} is already deployed to {e}; set override=true to replace it"
        )));
    }
    if let Some(check) = &state.deploy_check {
        if let Err(reason) = check.check(e, BundleType::Proxy, name, rev).await {
            found.push(violation(reason));
        }
    }
    Ok(found)
}

async fn deploy_report(state: MgmtState, target: Target, q: ReportQuery) -> ApiResult<Json<Value>> {
    let (o, e, name, rev) = &target;
    check_org(&state, o)?;
    environments::require(&state, e).await?;
    let arriving = placed(&state, e, name, rev).await?;
    let violations = violations(&state, &target, q.replace).await?;
    let leaving = |p: &Placed| &p.api_proxy == name && &p.environment == e;
    Ok(report(
        violations,
        routing(&state, e, &arriving, leaving).await?,
    ))
}

async fn undeploy_report(state: MgmtState, target: Target) -> ApiResult<Json<Value>> {
    let (o, e, name, rev) = &target;
    check_org(&state, o)?;
    environments::require(&state, e).await?;
    let current = deployments(&state, BundleType::Proxy, Some(e)).await?;
    if !current.iter().any(|(n, d)| n == name && &d.revision == rev) {
        return Err(ApiError::not_found(format!(
            "deployment of {name} revision {rev} in {e}"
        )));
    }
    let leaving = |p: &Placed| &p.api_proxy == name && &p.environment == e;
    Ok(report(Vec::new(), routing(&state, e, &[], leaving).await?))
}

pub fn routes() -> Router<MgmtState> {
    let base = "/apis/{name}/revisions/{rev}/deployments";
    let deploy = move |State(s), Path(t), Query(q)| deploy_report(s, t, q);
    let undeploy = move |State(s), Path(t)| undeploy_report(s, t);
    Router::new()
        .route(
            &env(&format!("{base}:generateDeployChangeReport")),
            post(deploy),
        )
        .route(
            &env(&format!("{base}:generateUndeployChangeReport")),
            post(undeploy),
        )
}
