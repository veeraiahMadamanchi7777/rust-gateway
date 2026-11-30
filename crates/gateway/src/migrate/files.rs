//! Files in a bundle that the gateway does not load: anything outside
//! the directories it knows, such as `integration-endpoints/`.

use super::report::{Finding, Section, Status};
use gw_bundle::RawBundle;

/// `manifests/` is written by Apigee's tooling and is not configuration.
const KNOWN: &[&str] = &[
    "policies",
    "proxies",
    "targets",
    "sharedflows",
    "resources",
    "manifests",
];

pub fn findings(raw: &RawBundle) -> Vec<Finding> {
    let nested = raw
        .files
        .keys()
        .filter_map(|path| path.split_once('/').map(|d| (path, d.0)));
    let stray = nested.filter(|(_, dir)| !KNOWN.contains(dir));
    let finding = |(path, dir): (&String, &str)| Finding {
        section: Section::Files,
        name: path.clone(),
        label: format!("`{path}`"),
        file: format!("{}/{path}", raw.kind.dir()),
        status: Status::Unsupported,
        notes: vec![format!("`{dir}/` is not loaded by this gateway")],
    };
    stray.map(finding).collect()
}
