//! `rust-gateway import mulesoft`: an export written in the scenario (a
//! YAML stream of Flex Gateway documents and API Manager JSON), or a file
//! or directory of the repository such as `compat/mulesoft/...`. The
//! checks are the shared import steps (`import.rs`, `import_files.rs`).

use crate::harness::repo_path;
use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use gateway::import::{Args, Source};

#[given("this MuleSoft export:")]
fn export(world: &mut GatewayWorld, step: &Step) {
    let text = world.docstring(step);
    world.import.source = Some((Source::Mulesoft, text));
}

/// The path is relative to the repository root.
#[when(expr = "I import the MuleSoft export {string}")]
fn import_path(world: &mut GatewayWorld, path: String) {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let args = Args {
        kind: Source::Mulesoft,
        path: repo_path(&path),
        more: Vec::new(),
        out: dir.path().join("out"),
        env: "test".into(),
        lambda_endpoint: None,
    };
    world.import.outcome = Some(gateway::import::import(&args));
    world.import.dir = Some(dir);
}

/// One file of a MuleSoft export given file by file, by its name.
#[given(expr = "the MuleSoft file {string}:")]
fn file(world: &mut GatewayWorld, name: String, step: &Step) {
    let text = world.docstring(step);
    world.import.more.push((name, text));
}

/// The files given with `the MuleSoft file ...`, imported as the
/// directory that holds them (as `import mulesoft <directory>`).
#[when("I import the MuleSoft files as one directory")]
fn import_dir(world: &mut GatewayWorld) {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let export = dir.path().join("export");
    std::fs::create_dir(&export).expect("the export directory");
    for (name, text) in &world.import.more {
        std::fs::write(export.join(name), text).expect("the file is written");
    }
    let args = Args {
        kind: Source::Mulesoft,
        path: export,
        more: Vec::new(),
        out: dir.path().join("out"),
        env: "test".into(),
        lambda_endpoint: None,
    };
    world.import.outcome = Some(gateway::import::import(&args));
    world.import.dir = Some(dir);
}

#[then(expr = "the import error mentions {string}")]
fn error_mentions(world: &mut GatewayWorld, text: String) {
    let outcome = world.import.outcome.as_ref().expect("nothing was imported");
    let error = outcome.as_ref().expect_err("the import succeeded");
    assert!(error.contains(&text), "`{text}` is not in: {error}");
}
