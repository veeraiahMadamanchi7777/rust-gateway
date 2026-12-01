//! `config.json` token replacement, on the Maven deploy plugin's own sample
//! (samples/mockapi-recommended/src/gateway/Mock-v1/config.json).

use gw_bundle::{apply_tokens, BundleKind, RawBundle, XPath};
use std::collections::BTreeMap;

const CONFIG: &str = r#"{"configurations": [
  {"name": "test",
   "policies": [{"name": "AM-Set-Headers.xml", "tokens": [
      {"xpath": "/AssignMessage/Set/Headers/Header[@name='ENV']", "value": "test"}]}],
   "proxies": [{"name": "default.xml", "tokens": [
      {"xpath": "/ProxyEndpoint/HTTPProxyConnection/BasePath", "value": "/v1/mock"}]}],
   "targets": [{"name": "default.xml", "tokens": [
      {"xpath": "/TargetEndpoint/HTTPTargetConnection/URL", "value": "https://mocktarget.apigee.net"}]}]},
  {"name": "prod",
   "policies": [{"name": "AM-Set-Headers.xml", "tokens": [
      {"xpath": "/AssignMessage/Set/Headers/Header[@name='ENV']", "value": "prod"}]}]}
]}"#;

fn bundle() -> RawBundle {
    let mut files = BTreeMap::new();
    let mut add = |path: &str, text: &str| files.insert(path.to_string(), text.as_bytes().to_vec());
    add(
        "policies/AM-Set-Headers.xml",
        "<AssignMessage name=\"AM-Set-Headers\"><Set><Headers>\
         <Header name=\"ENV\">dev</Header><Header name=\"Other\">keep</Header>\
         </Headers></Set></AssignMessage>",
    );
    add(
        "proxies/default.xml",
        "<ProxyEndpoint name=\"default\"><HTTPProxyConnection><BasePath>/dev</BasePath>\
         </HTTPProxyConnection></ProxyEndpoint>",
    );
    add(
        "targets/default.xml",
        "<TargetEndpoint name=\"default\"><HTTPTargetConnection><URL>http://dev</URL>\
         </HTTPTargetConnection></TargetEndpoint>",
    );
    RawBundle {
        kind: BundleKind::ApiProxy,
        files,
    }
}

fn text(raw: &RawBundle, path: &str) -> String {
    String::from_utf8(raw.files[path].clone()).unwrap()
}

#[test]
fn the_named_configuration_is_applied_to_policies_proxies_and_targets() {
    let mut raw = bundle();
    let report = apply_tokens(&mut raw, CONFIG, "test").unwrap().unwrap();
    assert_eq!((report.replaced, report.unmatched.len()), (3, 0));
    let policy = text(&raw, "policies/AM-Set-Headers.xml");
    assert!(
        policy.contains("<Header name=\"ENV\">test</Header>"),
        "{policy}"
    );
    assert!(
        policy.contains("<Header name=\"Other\">keep</Header>"),
        "{policy}"
    );
    assert!(text(&raw, "proxies/default.xml").contains("<BasePath>/v1/mock</BasePath>"));
    let target = text(&raw, "targets/default.xml");
    assert!(
        target.contains("<URL>https://mocktarget.apigee.net</URL>"),
        "{target}"
    );
}

#[test]
fn another_profile_gets_its_own_values_and_leaves_the_rest() {
    let mut raw = bundle();
    apply_tokens(&mut raw, CONFIG, "prod").unwrap().unwrap();
    assert!(text(&raw, "policies/AM-Set-Headers.xml").contains(">prod</Header>"));
    assert!(text(&raw, "proxies/default.xml").contains("<BasePath>/dev</BasePath>"));
}

#[test]
fn a_profile_with_no_configuration_changes_nothing() {
    let mut raw = bundle();
    assert_eq!(apply_tokens(&mut raw, CONFIG, "staging").unwrap(), None);
    assert_eq!(raw.files, bundle().files);
}

#[test]
fn a_rule_that_changes_nothing_is_reported() {
    let config = r#"{"configurations": [{"name": "test",
      "policies": [{"name": "Missing.xml", "tokens": []},
                   {"name": "AM-Set-Headers.xml", "tokens": [
                      {"xpath": "/AssignMessage/Set/Payload", "value": "x"}]}]}]}"#;
    let report = apply_tokens(&mut bundle(), config, "test")
        .unwrap()
        .unwrap();
    assert_eq!(report.replaced, 0);
    assert_eq!(report.unmatched.len(), 2, "{report:?}");
}

#[test]
fn attributes_indexes_and_text_are_addressed() {
    let mut raw = bundle();
    let config = r#"{"configurations": [{"name": "t", "policies": [{"name": "AM-Set-Headers.xml",
      "tokens": [{"xpath": "/AssignMessage/@name", "value": "Renamed"},
                 {"xpath": "/AssignMessage/Set/Headers/Header[2]/text()", "value": "second"}]}]}]}"#;
    apply_tokens(&mut raw, config, "t").unwrap().unwrap();
    let policy = text(&raw, "policies/AM-Set-Headers.xml");
    assert!(
        policy.contains("<AssignMessage name=\"Renamed\">"),
        "{policy}"
    );
    assert!(
        policy.contains("<Header name=\"Other\">second</Header>"),
        "{policy}"
    );
}

#[test]
fn an_xpath_outside_the_subset_is_refused_by_name() {
    for path in [
        "//Header",
        "Header",
        "/A/B[position()=1]",
        "/A/*/B",
        "/A/B[@x=1]",
    ] {
        let error = XPath::parse(path).unwrap_err();
        assert!(error.contains(path), "{error}");
    }
}
