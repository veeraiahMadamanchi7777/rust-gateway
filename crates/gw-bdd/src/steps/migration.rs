//! `rust-gateway migrate-check`, run in-process with the command's own
//! code (see `docs/design/MIGRATION.md`).

use crate::harness::repo_path;
use crate::GatewayWorld;
use cucumber::{then, when};
use gateway::migrate::Report;

#[when(expr = "I run migrate-check on {string}")]
fn check(world: &mut GatewayWorld, path: String) {
    let report = gateway::migrate::check(&repo_path(&path));
    world.report = Some(report.expect("the bundle loads"));
}

#[when("I run migrate-check on the inline bundle")]
fn check_inline(world: &mut GatewayWorld) {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let bundle = world.inline.write(dir.path());
    world.report = Some(gateway::migrate::check(&bundle).expect("the bundle loads"));
}

fn report(world: &GatewayWorld) -> &Report {
    world
        .report
        .as_ref()
        .expect("migrate-check was not run yet")
}

/// A policy or endpoint by name, with its status: `supported`,
/// `partially supported` or `unsupported`.
#[then(expr = "the migration report lists {string} as {string}")]
fn lists(world: &mut GatewayWorld, name: String, status: String) {
    let report = report(world);
    let found = report.findings.iter().find(|f| f.name == name);
    let found = found.unwrap_or_else(|| panic!("`{name}` is not in:\n{report}"));
    assert_eq!(found.status.to_string(), status, "\n{report}");
}

#[then(expr = "the migration report mentions {string}")]
fn mentions(world: &mut GatewayWorld, text: String) {
    let shown = report(world).to_string();
    assert!(shown.contains(&text), "`{text}` is not in:\n{shown}");
}

#[then(expr = "the migrate-check exit code is {int}")]
fn exit_code(world: &mut GatewayWorld, code: u8) {
    let report = report(world);
    assert_eq!(report.exit_code(), code, "\n{report}");
}
