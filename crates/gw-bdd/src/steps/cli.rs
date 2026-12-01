//! `rust-gateway validate` and `convert`, run in-process with the
//! commands' own code. Conversions write into a temporary "output
//! directory" the scenario owns.

use crate::harness::repo_path;
use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use gateway::validate::Outcome;
use std::path::{Path, PathBuf};

fn out_dir(world: &mut GatewayWorld) -> PathBuf {
    let made = || tempfile::tempdir().expect("a temporary directory");
    world.out_dir.get_or_insert_with(made).path().to_path_buf()
}

#[given(expr = "the inline bundle file {string}:")]
fn inline_file(world: &mut GatewayWorld, path: String, step: &Step) {
    let text = world.docstring(step);
    world.inline.files.insert(path, text);
}

#[when(expr = "I run validate on {string}")]
fn validate(world: &mut GatewayWorld, path: String) {
    let outcome = gateway::validate::check(&repo_path(&path));
    world.validation = Some(outcome.expect("the bundle loads"));
}

#[when("I run validate on the inline bundle")]
fn validate_inline(world: &mut GatewayWorld) {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let bundle = world.inline.write(dir.path());
    let outcome = gateway::validate::check(&bundle);
    world.validation = Some(outcome.expect("the bundle loads"));
}

fn validation(world: &GatewayWorld) -> &Outcome {
    world.validation.as_ref().expect("validate was not run yet")
}

#[then(expr = "the validate exit code is {int}")]
fn validate_code(world: &mut GatewayWorld, code: u8) {
    let outcome = validation(world);
    assert_eq!(outcome.exit_code(), code, "{outcome:?}");
}

#[then(expr = "validate prints the error {string}")]
fn validate_error(world: &mut GatewayWorld, text: String) {
    let outcome = validation(world);
    let found = outcome.errors.iter().any(|e| e.contains(&text));
    assert!(found, "no error mentions `{text}`: {outcome:?}");
}

#[then(expr = "validate prints the warning {string}")]
fn validate_warning(world: &mut GatewayWorld, text: String) {
    let outcome = validation(world);
    let found = outcome.warnings.iter().any(|w| w.contains(&text));
    assert!(found, "no warning mentions `{text}`: {outcome:?}");
}

#[then("validate prints no warning")]
fn validate_quiet(world: &mut GatewayWorld) {
    assert!(
        validation(world).warnings.is_empty(),
        "{:?}",
        validation(world)
    );
}

#[given(expr = "an output directory holding the file {string}")]
fn out_with_file(world: &mut GatewayWorld, path: String) {
    let file = out_dir(world).join(path);
    std::fs::create_dir_all(file.parent().expect("a parent")).expect("a directory");
    std::fs::write(file, "left from an earlier run").expect("the file is written");
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");
    for entry in std::fs::read_dir(from).expect("the source").flatten() {
        let target = to.join(entry.file_name());
        match entry.path().is_dir() {
            true => copy_tree(&entry.path(), &target),
            false => drop(std::fs::copy(entry.path(), target).expect("a copy")),
        }
    }
}

#[given(expr = "an output directory holding a copy of {string}")]
fn out_with_copy(world: &mut GatewayWorld, path: String) {
    let out = out_dir(world);
    copy_tree(&repo_path(&path), &out);
}

fn convert(world: &mut GatewayWorld, path: PathBuf, to: &str, force: bool) {
    let args = gateway::convert::Args {
        path,
        to: to.parse().expect("xml or yaml"),
        out: out_dir(world),
        force,
    };
    let outcome = gateway::convert::convert(&args);
    world.conversion = Some(outcome.map(|written| written.len()));
}

#[when(regex = r#"^I convert "([^"]+)" to (xml|yaml) into the output directory( with --force)?$"#)]
fn convert_bundle(world: &mut GatewayWorld, path: String, to: String, force: String) {
    convert(world, repo_path(&path), &to, !force.is_empty());
}

#[when(
    regex = r"^I convert the output directory to (xml|yaml) into the output directory( with --force)?$"
)]
fn convert_itself(world: &mut GatewayWorld, to: String, force: String) {
    let path = out_dir(world);
    convert(world, path, &to, !force.is_empty());
}

#[then("the conversion is refused")]
fn conversion_refused(world: &mut GatewayWorld) {
    let outcome = world.conversion.as_ref().expect("nothing was converted");
    assert!(outcome.is_err(), "the conversion wrote {outcome:?} file(s)");
}

#[then(expr = "the conversion error mentions {string}")]
fn conversion_error(world: &mut GatewayWorld, text: String) {
    let outcome = world.conversion.as_ref().expect("nothing was converted");
    let error = outcome.as_ref().expect_err("the conversion succeeded");
    assert!(error.contains(&text), "`{text}` is not in: {error}");
}

#[then(regex = r#"^the output directory (holds|does not hold) "([^"]+)"$"#)]
fn out_holds(world: &mut GatewayWorld, holds: String, path: String) {
    let exists = out_dir(world).join(&path).exists();
    assert_eq!(exists, holds == "holds", "{path}");
}
