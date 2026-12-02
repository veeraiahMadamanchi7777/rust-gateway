//! Apigee bundles and configuration directories, deployed unchanged
//! through the management API with the `deploy` and `apply` commands'
//! own code. Paths are relative to the repository root.

use crate::harness::repo_path;
use crate::GatewayWorld;
use cucumber::{given, then, when};
use std::path::PathBuf;

/// Import and deploy; the outcome is kept, not asserted.
pub async fn deploy(world: &mut GatewayWorld, path: PathBuf, env: &str) {
    deploy_as(world, path, env, None).await;
}

/// As [`deploy`], with the `config.json` profile named.
pub async fn deploy_as(
    world: &mut GatewayWorld,
    path: PathBuf,
    env: &str,
    profile: Option<String>,
) {
    let gw = world.gw().await;
    gw.ensure_environment(env).await;
    let args = gateway::deploy::Args {
        path,
        env: env.to_string(),
        name: None,
        config: None,
        profile,
        target: gw.target(),
    };
    let outcome = gateway::deploy::deploy(&args).await;
    gw.instance.progress.settle().await;
    world.deployment = Some(outcome);
}

#[given(expr = "the Apigee bundle {string} is deployed to {string}")]
async fn bundle_is_deployed(world: &mut GatewayWorld, path: String, env: String) {
    deploy(world, repo_path(&path), &env).await;
    deployment_succeeds(world);
}

#[when(expr = "I deploy the Apigee bundle {string} to {string}")]
async fn i_deploy(world: &mut GatewayWorld, path: String, env: String) {
    deploy(world, repo_path(&path), &env).await;
}

#[when(expr = "I deploy the Apigee bundle {string} to {string} with the profile {string}")]
async fn i_deploy_profile(world: &mut GatewayWorld, path: String, env: String, profile: String) {
    deploy_as(world, repo_path(&path), &env, Some(profile)).await;
}

#[given(expr = "the Apigee config directory {string} is applied")]
async fn config_is_applied(world: &mut GatewayWorld, path: String) {
    let gw = world.gw().await;
    let args = gateway::apply::Args {
        dir: repo_path(&path),
        target: gw.target(),
        options: Default::default(),
    };
    gateway::apply::apply(&args).await.expect("apply succeeds");
    gw.instance.progress.settle().await;
}

#[then("the deployment succeeds")]
pub fn deployment_succeeds(world: &mut GatewayWorld) {
    let outcome = world.deployment.as_ref().expect("nothing was deployed");
    if let Err(reason) = outcome {
        panic!("the deployment was refused: {reason}");
    }
}

#[then("the deployment is refused")]
fn deployment_is_refused(world: &mut GatewayWorld) {
    let outcome = world.deployment.as_ref().expect("nothing was deployed");
    assert!(outcome.is_err(), "the deployment succeeded: {outcome:?}");
}

#[then(expr = "the deployment error mentions {string}")]
fn deployment_error_mentions(world: &mut GatewayWorld, text: String) {
    let outcome = world.deployment.as_ref().expect("nothing was deployed");
    let reason = outcome.as_ref().expect_err("the deployment succeeded");
    assert!(reason.contains(&text), "`{text}` is not in: {reason}");
}
