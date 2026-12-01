//! Packaging a bundle for `deploy`: the zip that is imported, after the
//! Maven deploy plugin's `config.json` (when there is one) has replaced
//! the values of the chosen profile.

use crate::deploy::Args;
use gw_bundle::{apply_tokens, source_for, zip_bundle, TokenReport};
use std::path::{Path, PathBuf};

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// `--config`, or the `config.json` beside the bundle's `apiproxy/`.
fn config_file(args: &Args) -> Option<PathBuf> {
    if args.config.is_some() {
        return args.config.clone();
    }
    let beside = [
        args.path.join("config.json"),
        args.path.join("../config.json"),
    ];
    let found = beside.into_iter().find(|candidate| candidate.is_file());
    found.filter(|_| args.path.is_dir())
}

fn announce(file: &Path, profile: &str, report: Option<TokenReport>) {
    let Some(report) = report else {
        let shown = file.display();
        println!("{shown} has no configuration named `{profile}`; the bundle is deployed as it is");
        return;
    };
    println!(
        "{}: set {} value(s) for `{profile}`",
        file.display(),
        report.replaced
    );
    for unmatched in report.unmatched {
        println!("warning: {}: {unmatched}", file.display());
    }
}

/// The zip to import.
pub fn package(args: &Args) -> Result<Vec<u8>, String> {
    let Some(file) = config_file(args) else {
        return match args.path.is_dir() {
            true => gw_bundle::zip_directory(&args.path).map_err(|e| e.to_string()),
            false => std::fs::read(&args.path).map_err(|e| format!("{}: {e}", args.path.display())),
        };
    };
    let source = source_for(&args.path).map_err(|e| e.to_string())?;
    let mut raw = source.read().map_err(|e| e.to_string())?;
    let profile = args.profile.as_deref().unwrap_or(&args.env);
    let report = apply_tokens(&mut raw, &read(&file)?, profile)?;
    announce(&file, profile, report);
    zip_bundle(&raw).map_err(|e| e.to_string())
}
