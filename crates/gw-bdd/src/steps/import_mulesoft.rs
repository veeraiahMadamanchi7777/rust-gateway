//! `rust-gateway import mulesoft`: an export written in the scenario (a
//! YAML stream of Flex Gateway documents and API Manager JSON), or a file
//! or directory of the repository such as `compat/mulesoft/...`. The
//! checks are the shared import steps (`import.rs`, `import_files.rs`).

use crate::harness::repo_path;
use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, when};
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
    };
    world.import.outcome = Some(gateway::import::import(&args));
    world.import.dir = Some(dir);
}
