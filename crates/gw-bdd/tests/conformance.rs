use gw_bdd::unsourced_in;

const FEATURE: &str = r#"
Feature: Quota
  # Apigee: reference/policies/quota-policy#errors
  Scenario: documented
    Then x

  Scenario: no source
    Then x

  @assumed
  # Assumed: the page does not say what happens at the boundary
  Scenario: assumed with a reason
    Then x

  @assumed
  Scenario: assumed without a reason
    Then x

  @gateway-only
  Scenario Outline: tooling
    Then x
"#;

#[test]
fn a_scenario_without_a_source_is_named() {
    let found = unsourced_in("quota.feature", FEATURE);
    assert_eq!(
        found,
        [
            "quota.feature: Scenario: no source",
            "quota.feature: Scenario: assumed without a reason"
        ]
    );
}

#[test]
fn a_source_above_the_feature_or_the_rule_covers_its_scenarios() {
    let feature = "# Apigee: reference/policies/quota-policy\nFeature: Q\n  Scenario: a\n";
    assert!(unsourced_in("f", feature).is_empty());
    let rule =
        "Feature: Q\n  @gateway-only\n  Rule: r\n    Scenario: a\n  Rule: s\n    Scenario: b\n";
    assert_eq!(unsourced_in("f", rule), ["f: Scenario: b"]);
}

#[test]
fn an_import_scenario_may_cite_the_source_gateways_documentation() {
    let kong = "Feature: K\n  # Kong: app/_kong_plugins/cors/index.md\n  Scenario: a\n";
    assert!(unsourced_in("f", kong).is_empty());
    let other = "Feature: K\n  # Nginx: somewhere\n  Scenario: a\n";
    assert_eq!(unsourced_in("f", other), ["f: Scenario: a"]);
}
