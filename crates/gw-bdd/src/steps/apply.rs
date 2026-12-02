//! `rust-gateway apply`, with the outcome kept: what was written, what
//! was named as not applied, or why it failed. Paths are relative to
//! the repository root; configuration written in the scenario goes to a
//! temporary directory.

use crate::harness::repo_path;
use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use gateway::apply::{Applied, Options};
use std::path::PathBuf;

async fn apply(world: &mut GatewayWorld, dir: PathBuf) {
    apply_with(world, dir, Options::default()).await;
}

async fn apply_with(world: &mut GatewayWorld, dir: PathBuf, options: Options) {
    let gw = world.gw().await;
    let args = gateway::apply::Args {
        dir,
        target: gw.target(),
        options,
    };
    let outcome = gateway::apply::apply(&args).await;
    gw.instance.progress.settle().await;
    world.applied = Some(outcome);
}

#[when(expr = "I apply the Apigee config {string}")]
async fn apply_path(world: &mut GatewayWorld, path: String) {
    apply(world, repo_path(&path)).await;
}

pub(super) fn config_dir(world: &mut GatewayWorld) -> PathBuf {
    let made = || tempfile::tempdir().expect("a temporary directory");
    world
        .config_dir
        .get_or_insert_with(made)
        .path()
        .to_path_buf()
}

/// A file of the multi-file layout, such as `env/test/aliases.json`.
#[given(expr = "the Apigee config file {string}:")]
fn config_file(world: &mut GatewayWorld, path: String, step: &Step) {
    let text = world.docstring(step);
    let file = config_dir(world).join(path);
    std::fs::create_dir_all(file.parent().expect("a parent")).expect("a directory");
    std::fs::write(file, text).expect("the file is written");
}

#[when("I apply the Apigee config files")]
async fn apply_written(world: &mut GatewayWorld) {
    let dir = config_dir(world);
    apply(world, dir).await;
}

/// `--options create|update|delete|sync|none`.
#[when(expr = "I apply the Apigee config files with the option {string}")]
async fn apply_written_with(world: &mut GatewayWorld, option: String) {
    let dir = config_dir(world);
    let options = option.parse().expect("an apply option");
    apply_with(world, dir, options).await;
}

fn outcome(world: &GatewayWorld) -> &Result<Applied, String> {
    world.applied.as_ref().expect("nothing was applied yet")
}

#[then("the apply succeeds")]
fn succeeds(world: &mut GatewayWorld) {
    if let Err(error) = outcome(world) {
        panic!("apply failed: {error}");
    }
}

#[then("the apply fails")]
fn fails(world: &mut GatewayWorld) {
    assert!(
        outcome(world).is_err(),
        "apply succeeded: {:?}",
        outcome(world)
    );
}

#[then(expr = "the apply error mentions {string}")]
fn error_mentions(world: &mut GatewayWorld, text: String) {
    let error = outcome(world).as_ref().expect_err("apply succeeded");
    assert!(error.contains(&text), "`{text}` is not in: {error}");
}

/// A line of what apply said it did not apply.
#[then(expr = "apply reports {string}")]
fn reports(world: &mut GatewayWorld, text: String) {
    let applied = outcome(world).as_ref().expect("apply succeeded");
    assert!(applied.skipped.contains(&text), "{:?}", applied.skipped);
}
