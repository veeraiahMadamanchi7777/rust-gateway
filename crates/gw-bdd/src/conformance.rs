//! The rule that every scenario says where its expected values come
//! from (`docs/design/BDD.md`, "Where expected values come from"). Above
//! the scenario, or above its `Rule:` or `Feature:` line, there must be
//! one of:
//! - `# Apigee: <page>#<section>`: the Apigee documentation states it
//!   (for an import kit, `# Kong:`, `# AWS:` or `# MuleSoft:`: the source
//!   gateway's documentation states it);
//! - `@assumed` with `# Assumed: <reason>`: the documentation is silent;
//! - `@gateway-only`: this gateway's own tooling, with no Apigee
//!   counterpart (`migrate-check`, the management of the harness).

use std::path::Path;

/// Whether the comment and tag lines above a keyword give a source.
fn sourced(block: &[&str]) -> bool {
    let tagged = |tag: &str| block.iter().any(|l| l.split_whitespace().any(|t| t == tag));
    let noted = |prefix: &str| {
        block
            .iter()
            .any(|l| l.len() > prefix.len() && l.starts_with(prefix))
    };
    let documented = DOCUMENTED.iter().any(|prefix| noted(prefix));
    documented || tagged("@gateway-only") || (tagged("@assumed") && noted("# Assumed:"))
}

/// The documentation a scenario may cite: Apigee's, or for an import
/// kit the source gateway's (`docs/design/MIGRATION-KITS.md`, rule 3).
const DOCUMENTED: [&str; 4] = ["# Apigee:", "# Kong:", "# AWS:", "# MuleSoft:"];

/// The scenarios of one feature file that name no source, as `file: title`.
pub fn unsourced_in(file: &str, text: &str) -> Vec<String> {
    let (mut feature, mut rule, mut found) = (false, false, Vec::new());
    let mut block: Vec<&str> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('#') || line.starts_with('@') {
            block.push(line);
            continue;
        }
        if line.starts_with("Feature:") {
            feature = sourced(&block);
        } else if line.starts_with("Rule:") {
            rule = sourced(&block);
        } else if line.starts_with("Scenario") && !(feature || rule || sourced(&block)) {
            found.push(format!("{file}: {line}"));
        }
        if !line.is_empty() {
            block.clear();
        }
    }
    found
}

/// Every unsourced scenario in the `.feature` files directly under `dir`.
pub fn unsourced(dir: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut paths: Vec<_> = entries.map(|entry| entry.path()).collect();
    paths.sort();
    let features = paths
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "feature"));
    let check = |path: &std::path::PathBuf| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        unsourced_in(&name, &std::fs::read_to_string(path).unwrap_or_default())
    };
    features.flat_map(check).collect()
}
