//! What an import wrote: its bundles judged by `migrate-check`, its
//! files, and its bundles and configuration deployed to the scenario's
//! gateway (shared flows, then `apply`, then the proxies).

use super::bundles::{deploy, deployment_succeeds};
use crate::GatewayWorld;
use cucumber::{given, then, when};

/// Every bundle directory of the import.
fn bundles(world: &GatewayWorld) -> Vec<String> {
    world.import.imported().bundles.clone()
}

#[then("every imported bundle passes migrate-check")]
fn all_supported(world: &mut GatewayWorld) {
    let out = world.import.out();
    for bundle in bundles(world) {
        let report = gateway::migrate::check(&out.join(&bundle)).expect("the bundle loads");
        assert_eq!(report.exit_code(), 0, "{bundle}:\n{report}");
    }
}

#[then(expr = "the imported file {string} contains {string}")]
fn file_contains(world: &mut GatewayWorld, path: String, text: String) {
    let file = world.import.out().join(&path);
    let shown = std::fs::read_to_string(&file).unwrap_or_else(|_| panic!("no file {path}"));
    assert!(shown.contains(&text), "`{text}` is not in {path}:\n{shown}");
}

#[then(expr = "no imported bundle contains {string}")]
fn no_bundle_contains(world: &mut GatewayWorld, text: String) {
    let imported = world.import.imported();
    let in_bundles = imported
        .files
        .iter()
        .filter(|(p, _)| !p.starts_with("config/"));
    for (path, content) in in_bundles {
        assert!(!content.contains(&text), "`{text}` is in {path}");
    }
}

async fn apply(world: &mut GatewayWorld) {
    let dir = world.import.out().join("config");
    if !dir.exists() {
        return;
    }
    let gw = world.gw().await;
    let args = gateway::apply::Args {
        dir,
        target: gw.target(),
        options: Default::default(),
    };
    gateway::apply::apply(&args).await.expect("apply succeeds");
    gw.instance.progress.settle().await;
}

async fn deploy_all(world: &mut GatewayWorld, env: String, shared: bool) {
    let out = world.import.out();
    for bundle in bundles(world) {
        if out.join(&bundle).join("sharedflowbundle").exists() == shared {
            deploy(world, out.join(&bundle), &env).await;
            deployment_succeeds(world);
        }
    }
}

#[given(expr = "the import is deployed to {string}")]
#[when(expr = "I deploy the import to {string}")]
async fn deploy_import(world: &mut GatewayWorld, env: String) {
    world.gw().await.ensure_environment(&env).await;
    deploy_all(world, env.clone(), true).await;
    apply(world).await;
    deploy_all(world, env, false).await;
}
