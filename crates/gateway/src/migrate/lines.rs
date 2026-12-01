//! The findings as the lines `validate` and `deploy` print.

use super::report::{Finding, Status};
use super::{files, inspect};
use gw_bundle::{source_for, Bundle};
use std::path::Path;

fn line(finding: Finding) -> String {
    let notes = finding.notes.join("; ");
    format!("{}: {}: {notes}", finding.file, finding.label)
}

/// One line per file that deploys but holds something the gateway does
/// not act on; printed by `validate` and `deploy`.
pub fn warnings(bundle: &Bundle) -> Vec<String> {
    let partial = |f: &Finding| f.status == Status::Partial;
    inspect(bundle)
        .into_iter()
        .filter(partial)
        .map(line)
        .collect()
}

/// One line per policy or endpoint a deployment would refuse because
/// its configuration cannot be honoured. A policy type the gateway does
/// not have is left to the bundle's own validation rule.
pub fn refusals(bundle: &Bundle) -> Vec<String> {
    let refused = |f: &Finding| {
        let unknown_type = f.notes.iter().any(|n| n.starts_with("policy type"));
        f.status == Status::Unsupported && !unknown_type
    };
    inspect(bundle)
        .into_iter()
        .filter(refused)
        .map(line)
        .collect()
}

/// One line per file of the bundle at `path` that the gateway does not
/// load. Such a bundle deploys; the files are left out.
pub fn stray_files(path: &Path) -> Vec<String> {
    let raw = source_for(path).and_then(|source| source.read());
    let found = raw.map(|raw| files::findings(&raw)).unwrap_or_default();
    found.into_iter().map(line).collect()
}
