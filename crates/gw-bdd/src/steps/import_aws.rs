//! The files of an AWS API Gateway import: the OpenAPI export, and the
//! AWS CLI's JSON output beside it (stages, domain names, base path
//! mappings, API keys, usage plans), each under its own file name.

use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, when};
use gateway::import::{Args, Source};
use std::path::PathBuf;

#[given("this AWS export:")]
fn export(world: &mut GatewayWorld, step: &Step) {
    let text = world.docstring(step);
    world.import.source = Some((Source::Aws, text));
}

/// Every `.yaml`, `.yml` and `.json` file of a directory of the
/// repository (`compat/aws`), in name order, as one AWS import.
#[when(expr = "I import the AWS export files in {string}")]
fn import_dir(world: &mut GatewayWorld, dir: String) {
    let entries = std::fs::read_dir(crate::harness::repo_path(&dir)).expect("the directory");
    let kept = |p: &PathBuf| {
        p.extension()
            .is_some_and(|e| e == "yaml" || e == "yml" || e == "json")
    };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(kept).collect();
    files.sort();
    let out = tempfile::tempdir().expect("a temporary directory");
    let args = Args {
        kind: Source::Aws,
        path: files.remove(0),
        more: files,
        out: out.path().join("out"),
        env: "test".into(),
        lambda_endpoint: world.import.lambda_endpoint.clone(),
    };
    world.import.outcome = Some(gateway::import::import(&args));
    world.import.dir = Some(out);
}

/// Another file of the export, named as the AWS CLI's output was saved.
#[given(expr = "the AWS file {string}:")]
fn file(world: &mut GatewayWorld, name: String, step: &Step) {
    let text = world.docstring(step);
    world.import.more.push((name, text));
}

/// `--lambda-endpoint`: where the import's bundles call Lambda.
#[given(expr = "the import's Lambda endpoint is {string}")]
async fn lambda_endpoint(world: &mut GatewayWorld, url: String) {
    world.gw().await;
    world.import.lambda_endpoint = Some(world.expand(&url));
}
