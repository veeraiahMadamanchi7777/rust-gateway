//! `rust-gateway validate <bundle>`: the bundle's own rules, plus what
//! `migrate-check` finds, judged as a deployment judges it: what would
//! be refused is an error (exit 1), what deploys but is not acted on is
//! a warning (`docs/design/MIGRATION.md`, rule 4).

use crate::migrate;
use gw_bundle::{default_rules, load_bundle, validate_with, Bundle, BundleKind, SupportedPolicies};
use gw_core::PolicyRegistry;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(clap::Args)]
pub struct Args {
    /// A bundle directory (or one holding apiproxy/ or sharedflowbundle/),
    /// or a bundle zip archive.
    pub path: PathBuf,
}

/// What `validate` found in a bundle that loads.
#[derive(Debug, Clone, Default)]
pub struct Outcome {
    pub summary: String,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl Outcome {
    pub fn exit_code(&self) -> u8 {
        u8::from(!self.errors.is_empty())
    }
}

fn summary(bundle: &Bundle) -> String {
    let kind = match bundle.kind() {
        BundleKind::ApiProxy => "API proxy",
        BundleKind::SharedFlow => "shared flow",
    };
    format!("{kind} `{}` revision {}", bundle.name(), bundle.revision())
}

/// Check the bundle at `path`; `Err` when it does not load at all.
pub fn check(path: &Path) -> Result<Outcome, String> {
    let bundle = load_bundle(path).map_err(|e| e.to_string())?;
    let mut registry = PolicyRegistry::default();
    gw_policies::register_all(&mut registry);
    let mut rules = default_rules();
    rules.push(Box::new(SupportedPolicies::new(&registry)));
    let found = validate_with(&bundle, &rules);
    let mut errors: Vec<String> = found.iter().map(ToString::to_string).collect();
    errors.extend(migrate::refusals(&bundle));
    let mut warnings = migrate::warnings(&bundle);
    warnings.extend(migrate::stray_files(path));
    Ok(Outcome {
        summary: summary(&bundle),
        errors,
        warnings,
    })
}

pub fn run(args: &Args) -> ExitCode {
    let outcome = match check(&args.path) {
        Ok(outcome) => outcome,
        Err(error) => {
            println!("error: {error}");
            return ExitCode::FAILURE;
        }
    };
    for error in &outcome.errors {
        println!("error: {error}");
    }
    for warning in &outcome.warnings {
        println!("warning: {warning}");
    }
    match outcome.errors.len() {
        0 => println!("{}: valid", outcome.summary),
        problems => println!("{}: {problems} problem(s)", outcome.summary),
    }
    ExitCode::from(outcome.exit_code())
}
