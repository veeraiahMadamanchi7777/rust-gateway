//! `rust-gateway migrate-check <bundle>`: what in an Apigee bundle this
//! gateway runs as it is, runs in part, or cannot run. The rules are in
//! `docs/design/MIGRATION.md`.

mod endpoint_tables;
mod endpoints;
mod files;
mod lines;
mod policies;
mod report;

pub use lines::{refusals, stray_files, warnings};
pub use report::{Finding, Report, Section, Status};

use gw_bundle::{load_from, source_for, Bundle, BundleKind};
use gw_core::PolicyRegistry;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(clap::Args)]
pub struct Args {
    /// An Apigee bundle: a directory (or one holding apiproxy/ or
    /// sharedflowbundle/), or a zip archive.
    pub path: PathBuf,
}

fn title(bundle: &Bundle) -> String {
    let kind = match bundle.kind() {
        BundleKind::ApiProxy => "API proxy",
        BundleKind::SharedFlow => "shared flow",
    };
    format!("{kind} `{}` revision {}", bundle.name(), bundle.revision())
}

fn registry() -> PolicyRegistry {
    let mut registry = PolicyRegistry::default();
    gw_policies::register_all(&mut registry);
    registry
}

/// The policy and endpoint findings of a loaded bundle.
pub fn inspect(bundle: &Bundle) -> Vec<Finding> {
    let mut findings = policies::findings(bundle, &registry());
    findings.extend(endpoints::findings(bundle));
    findings
}

pub fn check(path: &Path) -> Result<Report, String> {
    let source = source_for(path).map_err(|e| e.to_string())?;
    let raw = source.read().map_err(|e| e.to_string())?;
    let bundle = load_from(source.as_ref()).map_err(|e| e.to_string())?;
    let mut findings = inspect(&bundle);
    findings.extend(files::findings(&raw));
    Ok(Report {
        bundle: title(&bundle),
        findings,
    })
}

pub fn run(args: &Args) -> ExitCode {
    match check(&args.path) {
        Ok(report) => {
            print!("{report}");
            ExitCode::from(report.exit_code())
        }
        Err(error) => {
            println!("error: {error}");
            ExitCode::from(2)
        }
    }
}
