//! Every registered jump has a scenario: some scenario of the gateway's
//! features is tagged `@jump-<source>-<plugin>`.

use std::path::Path;

fn feature_text() -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gateway/tests/features");
    let entries = std::fs::read_dir(&dir).expect("the gateway's features");
    let files = entries.flatten().map(|e| e.path());
    let features = files.filter(|p| p.extension().is_some_and(|e| e == "feature"));
    features
        .map(|p| std::fs::read_to_string(p).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}

fn tagged(text: &str, tag: &str) -> bool {
    let lines = text.lines().map(str::trim).filter(|l| l.starts_with('@'));
    let mut tags = lines.flat_map(str::split_whitespace);
    tags.any(|t| t == tag)
}

#[test]
fn every_kong_jump_has_a_scenario() {
    let registry = gw_import::kong::jumps::registry();
    let text = feature_text();
    let missing: Vec<String> = registry
        .names()
        .into_iter()
        .map(|name| format!("@jump-{}-{name}", registry.source()))
        .filter(|tag| !tagged(&text, tag))
        .collect();
    assert!(missing.is_empty(), "jumps with no scenario: {missing:?}");
}

#[test]
fn every_aws_jump_has_a_scenario() {
    let registry = gw_import::aws::jumps::registry();
    let text = feature_text();
    let missing: Vec<String> = registry
        .names()
        .into_iter()
        .map(|name| format!("@jump-{}-{name}", registry.source()))
        .filter(|tag| !tagged(&text, tag))
        .collect();
    assert!(missing.is_empty(), "jumps with no scenario: {missing:?}");
}

#[test]
fn the_check_sees_a_missing_tag() {
    assert!(tagged("  @assumed @jump-kong-cors\n", "@jump-kong-cors"));
    assert!(!tagged("  @assumed @jump-kong-cors-x\n", "@jump-kong-cors"));
}
