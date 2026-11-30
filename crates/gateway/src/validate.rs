use gw_bundle::{default_rules, load_bundle, validate_with, Bundle, BundleKind, SupportedPolicies};
use gw_core::PolicyRegistry;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(clap::Args)]
pub struct Args {
    /// A bundle directory (or one holding apiproxy/ or sharedflowbundle/),
    /// or a bundle zip archive.
    path: PathBuf,
}

pub fn run(args: &Args) -> ExitCode {
    let bundle = match load_bundle(&args.path) {
        Ok(bundle) => bundle,
        Err(error) => {
            println!("error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut registry = PolicyRegistry::default();
    gw_policies::register_all(&mut registry);
    let mut rules = default_rules();
    rules.push(Box::new(SupportedPolicies::new(&registry)));
    let found = validate_with(&bundle, &rules);
    for diagnostic in &found {
        println!("error: {diagnostic}");
    }
    for warning in gateway::migrate::warnings(&bundle) {
        println!("warning: {warning}");
    }
    if found.is_empty() {
        println!("{}: valid", summary(&bundle));
        ExitCode::SUCCESS
    } else {
        println!("{}: {} problem(s)", summary(&bundle), found.len());
        ExitCode::FAILURE
    }
}

fn summary(bundle: &Bundle) -> String {
    let kind = match bundle.kind() {
        BundleKind::ApiProxy => "API proxy",
        BundleKind::SharedFlow => "shared flow",
    };
    format!("{kind} `{}` revision {}", bundle.name(), bundle.revision())
}
