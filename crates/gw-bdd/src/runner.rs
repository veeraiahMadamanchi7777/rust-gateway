//! Runs a directory of feature files. Scenarios tagged `@known-gap`
//! (a gap listed in `docs/design/STATUS.md`) are run and reported but do
//! not fail the build; every other scenario must pass, and a step with
//! no definition counts as a failure. A scenario that does not say where
//! its expected values come from fails the run before anything starts.

use crate::GatewayWorld;
use cucumber::gherkin::{Feature, Rule, Scenario};
use cucumber::{writer::Stats, World};
use std::path::Path;

pub const KNOWN_GAP: &str = "known-gap";

fn is_known_gap(feature: &Feature, rule: Option<&Rule>, scenario: &Scenario) -> bool {
    let tagged = |tags: &[String]| tags.iter().any(|tag| tag.starts_with(KNOWN_GAP));
    tagged(&scenario.tags) || tagged(&feature.tags) || rule.is_some_and(|r| tagged(&r.tags))
}

/// The scenarios that must pass; true when all did.
async fn required(features: &Path) -> bool {
    let cucumber = GatewayWorld::cucumber()
        .with_default_cli()
        .max_concurrent_scenarios(8)
        .fail_on_skipped();
    let done = cucumber
        .filter_run(features, |f, r, s| {
            !is_known_gap(f, r, s) && crate::cluster::can_run(s)
        })
        .await;
    !done.execution_has_failed()
}

/// The `@known-gap` scenarios, which may fail.
async fn known_gaps(features: &Path) {
    let cucumber = GatewayWorld::cucumber()
        .with_default_cli()
        .max_concurrent_scenarios(8)
        .fail_on_skipped();
    println!("\n@known-gap scenarios (reported, not required to pass):");
    let done = cucumber.filter_run(features, is_known_gap).await;
    let (passed, failed) = (done.passed_steps(), done.failed_steps());
    println!("@known-gap: {failed} scenario(s) still failing");
    if failed == 0 && passed > 0 {
        println!("@known-gap: every tagged scenario passes; remove the tags");
    }
}

/// AWS's documented example keys (and the session token of AWS's
/// signing test suite) as the process's AWS credentials, for scenarios
/// with `<Credentials source="environment"/>`. They replace whatever the
/// machine has, so a scenario never reads real credentials.
fn example_aws_environment() {
    let values = [
        ("AWS_ACCESS_KEY_ID", "AKIDEXAMPLE"),
        (
            "AWS_SECRET_ACCESS_KEY",
            "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
        ),
        (
            "AWS_SESSION_TOKEN",
            "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267",
        ),
    ];
    for (name, value) in values {
        std::env::set_var(name, value);
    }
}

/// Run every feature under `features`; exits non-zero when a scenario
/// that is not a known gap fails.
pub async fn run(features: impl AsRef<Path>) {
    let features = features.as_ref();
    example_aws_environment();
    let unsourced = crate::conformance::unsourced(features);
    if !unsourced.is_empty() {
        println!("scenarios with no `# Apigee:` reference, `@assumed` or `@gateway-only`");
        println!("(docs/design/BDD.md):\n  {}", unsourced.join("\n  "));
        std::process::exit(1);
    }
    let passed = required(features).await;
    known_gaps(features).await;
    if !passed {
        std::process::exit(1);
    }
}
