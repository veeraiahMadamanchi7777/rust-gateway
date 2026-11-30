mod common;
use common::{edit, example, memory, raw};
use gw_bundle::{load_bundle, load_from, validate, validate_with, Diagnostic, RawBundle};
use gw_bundle::{SupportedPolicies, ValidationRule};
use gw_core::PolicyRegistry;

fn diagnostics(raw: RawBundle) -> Vec<Diagnostic> {
    validate(&load_from(&memory(raw)).unwrap())
}

/// Exactly one diagnostic, from the given rule; returns its display text.
fn only(found: &[Diagnostic], rule: &str) -> String {
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule, rule);
    found[0].to_string()
}

#[test]
fn the_examples_are_valid() {
    for name in [
        "weatherapi",
        "weatherapi-yaml",
        "security-sharedflow",
        "security-sharedflow-yaml",
    ] {
        let found = validate(&load_bundle(example(name)).unwrap());
        assert!(found.is_empty(), "{name}: {found:?}");
    }
}

#[test]
fn a_step_must_name_an_existing_policy() {
    let mut raw = raw("weatherapi");
    edit(
        &mut raw,
        "proxies/default.xml",
        "<Name>EV-Location</Name>",
        "<Name>EV-Missing</Name>",
    );
    let found = diagnostics(raw);
    let text = only(&found, "step-policy-exists");
    assert_eq!(found[0].file, "apiproxy/proxies/default.xml");
    assert_eq!(
        found[0].element,
        "ProxyEndpoint[default]/Flows/Flow[forecast]/Request/Step"
    );
    assert!(
        text.contains("apiproxy/proxies/default.xml") && text.contains("EV-Missing"),
        "{text}"
    );
}

#[test]
fn a_shared_flow_step_must_name_an_existing_policy() {
    let mut raw = raw("security-sharedflow");
    raw.files.remove("policies/SA-Protect.xml");
    let found = diagnostics(raw);
    only(&found, "step-policy-exists");
    assert_eq!(found[0].file, "sharedflowbundle/sharedflows/default.xml");
    assert_eq!(found[0].element, "SharedFlow[default]/Step");
}

#[test]
fn a_route_rule_must_name_an_existing_target_endpoint() {
    let mut raw = raw("weatherapi");
    let from = "<TargetEndpoint>default</TargetEndpoint>";
    edit(
        &mut raw,
        "proxies/default.xml",
        from,
        "<TargetEndpoint>backup</TargetEndpoint>",
    );
    let found = diagnostics(raw);
    let text = only(&found, "route-target-exists");
    assert_eq!(found[0].file, "apiproxy/proxies/default.xml");
    assert_eq!(
        found[0].element,
        "ProxyEndpoint[default]/RouteRule[default]/TargetEndpoint"
    );
    assert!(text.contains("backup"), "{text}");
}

#[test]
fn base_path_must_be_present() {
    let mut raw = raw("weatherapi");
    edit(
        &mut raw,
        "proxies/default.xml",
        "<BasePath>/v1/weather</BasePath>",
        "",
    );
    let found = diagnostics(raw);
    only(&found, "base-path");
    assert_eq!(found[0].file, "apiproxy/proxies/default.xml");
    assert_eq!(
        found[0].element,
        "ProxyEndpoint[default]/HTTPProxyConnection/BasePath"
    );
}

#[test]
fn base_path_must_not_start_with_a_wildcard_segment() {
    let mut raw = raw("weatherapi");
    edit(
        &mut raw,
        "proxies/default.xml",
        "<BasePath>/v1/weather",
        "<BasePath>/*/weather",
    );
    let found = diagnostics(raw);
    let text = only(&found, "base-path");
    assert!(text.contains("/*/weather"), "{text}");

    let mut raw = common::raw("weatherapi");
    edit(
        &mut raw,
        "proxies/default.xml",
        "<BasePath>/v1/weather",
        "<BasePath>/v1/*/weather",
    );
    assert!(diagnostics(raw).is_empty());
}

#[test]
fn policy_name_attributes_must_be_unique() {
    let mut raw = raw("weatherapi");
    let copy = raw.files["policies/SA-RateLimit.xml"].clone();
    raw.files.insert("policies/SA-Second.xml".into(), copy);
    let found = diagnostics(raw);
    let text = only(&found, "unique-policy-names");
    assert_eq!(found[0].file, "apiproxy/policies/SA-Second.xml");
    assert_eq!(found[0].element, "SpikeArrest[SA-RateLimit]");
    assert!(
        text.contains("apiproxy/policies/SA-RateLimit.xml"),
        "{text}"
    );
}

#[test]
fn policy_file_names_must_be_unique() {
    let mut raw = raw("weatherapi");
    let twin = "SpikeArrest:\n  name: SA-Other\n  Rate: 5ps\n";
    raw.files
        .insert("policies/SA-RateLimit.yaml".into(), twin.into());
    let found = diagnostics(raw);
    let text = only(&found, "unique-policy-names");
    assert_eq!(found[0].file, "apiproxy/policies/SA-RateLimit.yaml");
    assert_eq!(found[0].element, "SpikeArrest[SA-Other]");
    assert!(
        text.contains("apiproxy/policies/SA-RateLimit.xml"),
        "{text}"
    );
}

#[test]
fn unsupported_policy_kinds_are_reported_against_a_registry() {
    let mut registry = PolicyRegistry::default();
    for kind in [
        "SpikeArrest",
        "VerifyAPIKey",
        "AssignMessage",
        "ExtractVariables",
        "Quota",
    ] {
        registry.register(kind, |_| {
            Err(gw_core::ConfigError::new("test", "not built"))
        });
    }
    let bundle = load_bundle(example("weatherapi")).unwrap();
    let rules: Vec<Box<dyn ValidationRule>> = vec![Box::new(SupportedPolicies::new(&registry))];
    let found = validate_with(&bundle, &rules);
    let text = only(&found, "supported-policies");
    assert_eq!(found[0].file, "apiproxy/policies/RF-UnknownResource.xml");
    assert_eq!(found[0].element, "RaiseFault[RF-UnknownResource]");
    assert!(text.contains("RaiseFault"), "{text}");
}
