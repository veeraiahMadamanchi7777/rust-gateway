//! `rust-gateway import`, run in-process with the command's own code: an
//! export written in the scenario is translated into a temporary output
//! directory, and the report, the files and the exit code are checked.

use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use gateway::import::{Args, Source};
use gw_import::Import;
use std::path::PathBuf;

/// The scenario's export and, once imported, the outcome.
#[derive(Default)]
pub struct ImportRun {
    pub source: Option<(Source, String)>,
    /// More files of the export, by file name (`steps/import_aws.rs`).
    pub more: Vec<(String, String)>,
    /// `--lambda-endpoint` (`steps/import_aws.rs`).
    pub lambda_endpoint: Option<String>,
    pub dir: Option<tempfile::TempDir>,
    pub outcome: Option<Result<Import, String>>,
}

impl ImportRun {
    /// The output directory of the import.
    pub fn out(&self) -> PathBuf {
        let dir = self.dir.as_ref().expect("nothing was imported yet");
        dir.path().join("out")
    }

    pub fn imported(&self) -> &Import {
        match self.outcome.as_ref().expect("nothing was imported yet") {
            Ok(imported) => imported,
            Err(error) => panic!("the import failed: {error}"),
        }
    }
}

fn source(kind: &str) -> Source {
    match kind {
        "generic" => Source::Generic,
        "Kong" => Source::Kong,
        other => panic!("no import kind `{other}`"),
    }
}

#[given(regex = r"^this (generic|Kong) export:$")]
fn export(world: &mut GatewayWorld, kind: String, step: &Step) {
    let text = world.docstring(step);
    world.import.source = Some((source(&kind), text));
}

/// An export file in the repository, such as `compat/kong/shop.yaml`.
#[given(regex = r#"^the (generic|Kong) export "([^"]+)"$"#)]
fn export_file(world: &mut GatewayWorld, kind: String, path: String) {
    let text = std::fs::read_to_string(crate::harness::repo_path(&path)).expect("the export");
    world.import.source = Some((source(&kind), text));
}

#[when("I import it")]
fn import(world: &mut GatewayWorld) {
    let (kind, text) = world.import.source.clone().expect("no export was given");
    let dir = tempfile::tempdir().expect("a temporary directory");
    let path = dir.path().join("export.yaml");
    std::fs::write(&path, text).expect("the export is written");
    let more = world.import.more.iter().map(|(name, text)| {
        let file = dir.path().join(name);
        std::fs::write(&file, text).expect("the file is written");
        file
    });
    let args = Args {
        kind,
        path,
        more: more.collect(),
        out: dir.path().join("out"),
        env: "test".into(),
        lambda_endpoint: world.import.lambda_endpoint.clone(),
    };
    world.import.outcome = Some(gateway::import::import(&args));
    world.import.dir = Some(dir);
}

fn report_text(world: &GatewayWorld) -> String {
    std::fs::read_to_string(world.import.out().join("REPORT.md")).expect("REPORT.md")
}

/// An object of the export by its name in the report, without
/// backquotes, and its list: `translated`, `approximated` or
/// `not translated`.
#[then(expr = "the import report lists {string} as {string}")]
fn lists(world: &mut GatewayWorld, object: String, fidelity: String) {
    let report = &world.import.imported().report;
    let found = report.find(&object);
    let found = found.unwrap_or_else(|| panic!("`{object}` is not in:\n{report}"));
    assert_eq!(found.fidelity.to_string(), fidelity, "\n{report}");
}

#[then(expr = "the import report mentions {string}")]
fn mentions(world: &mut GatewayWorld, text: String) {
    let shown = report_text(world);
    assert!(shown.contains(&text), "`{text}` is not in:\n{shown}");
}

#[then(expr = "the import report does not mention {string}")]
fn does_not_mention(world: &mut GatewayWorld, text: String) {
    let shown = report_text(world);
    assert!(!shown.contains(&text), "`{text}` is in:\n{shown}");
}

#[then(expr = "the import exit code is {int}")]
fn exit_code(world: &mut GatewayWorld, code: u8) {
    let report = &world.import.imported().report;
    assert_eq!(report.exit_code(), code, "\n{report}");
}

#[then("the import fails")]
fn fails(world: &mut GatewayWorld) {
    let outcome = world.import.outcome.as_ref().expect("nothing was imported");
    assert!(outcome.is_err(), "the import succeeded");
}
