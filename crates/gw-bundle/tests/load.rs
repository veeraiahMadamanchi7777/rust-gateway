mod common;
use common::{edit, example, memory, raw, scratch};
use gw_bundle::{load_bundle, load_from, BundleKind, LoadError, RouteTarget, TargetConnection};
use std::io::Write;

#[test]
fn proxy_bundle_loads_into_the_typed_model() {
    let bundle = load_bundle(example("weatherapi")).unwrap();
    assert_eq!(bundle.kind(), BundleKind::ApiProxy);
    let proxy = bundle.as_proxy().unwrap();
    assert_eq!(
        (proxy.name.as_str(), proxy.revision.as_str()),
        ("weatherapi", "1")
    );
    assert_eq!(proxy.policies.len(), 9);
    assert_eq!(proxy.policies["Q-ProductQuota"].kind, "Quota");
    assert_eq!(proxy.policies["SA-RateLimit"].kind, "SpikeArrest");

    let endpoint = &proxy.proxy_endpoints[0];
    assert_eq!(endpoint.name, "default");
    assert_eq!(endpoint.base_path, "/v1/weather");
    assert_eq!(endpoint.properties["allow.http10"], "false");
    let pre: Vec<_> = endpoint
        .pre_flow
        .request
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    let quota = "Q-ProductQuota";
    assert_eq!(
        pre,
        ["SA-RateLimit", "VA-VerifyKey", quota, "AM-RemoveApiKey"]
    );
    assert_eq!(
        endpoint.pre_flow.request[1]
            .condition
            .as_ref()
            .unwrap()
            .source(),
        r#"request.verb != "OPTIONS""#
    );
    let flows: Vec<_> = endpoint.flows.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(flows, ["forecast", "current", "unknown-resource"]);
    assert!(endpoint.flows[0].condition.is_some());
    assert!(endpoint.flows[2].condition.is_none());
    assert_eq!(endpoint.post_flow.response[0].name, "AM-AddCorsHeaders");
}

#[test]
fn proxy_bundle_loads_fault_rules_routes_and_targets() {
    let bundle = load_bundle(example("weatherapi")).unwrap();
    let proxy = bundle.as_proxy().unwrap();
    let endpoint = &proxy.proxy_endpoints[0];
    assert_eq!(endpoint.fault_rules[0].name, "invalid-key");
    assert_eq!(endpoint.fault_rules[0].steps[0].name, "AM-InvalidKey");
    assert!(endpoint.fault_rules[0].condition.is_some());
    let default = endpoint.default_fault_rule.as_ref().unwrap();
    assert_eq!(
        (default.name.as_str(), default.always_enforce),
        ("default-fault", false)
    );
    assert_eq!(default.steps[0].name, "AM-DefaultFault");
    assert_eq!(endpoint.route_rules[0].target, RouteTarget::Null);
    assert_eq!(
        endpoint.route_rules[1].target,
        RouteTarget::Endpoint("default".into())
    );

    let target = &proxy.target_endpoints[0];
    assert_eq!(target.name, "default");
    let TargetConnection::Http(connection) = &target.connection else {
        panic!("expected an HTTP target connection");
    };
    let balancer = connection.child("LoadBalancer").unwrap();
    assert_eq!(balancer.children_named("Server").count(), 3);
}

#[test]
fn shared_flow_bundle_loads() {
    let bundle = load_bundle(example("security-sharedflow")).unwrap();
    assert_eq!(bundle.kind(), BundleKind::SharedFlow);
    let shared = bundle.as_shared_flow().unwrap();
    assert_eq!(
        (shared.name.as_str(), shared.revision.as_str()),
        ("security", "1")
    );
    assert_eq!(shared.flows[0].name, "default");
    let steps: Vec<_> = shared.flows[0]
        .steps
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    assert_eq!(steps, ["SA-Protect", "VA-VerifyKey"]);
    assert!(shared.flows[0].steps[1].condition.is_some());
    assert_eq!(shared.policies.len(), 2);
}

#[test]
fn xml_bundle_and_its_yaml_twin_load_to_equal_models() {
    for name in ["weatherapi", "security-sharedflow"] {
        let xml = load_bundle(example(name)).unwrap();
        let yaml = load_bundle(example(&format!("{name}-yaml"))).unwrap();
        assert_eq!(xml.content, yaml.content, "{name}");
    }
}

#[test]
fn bundle_root_may_be_the_given_path_or_hold_the_bundle_directory() {
    let outer = load_bundle(example("weatherapi")).unwrap();
    let inner = load_bundle(example("weatherapi/apiproxy")).unwrap();
    assert_eq!(outer.content, inner.content);
}

fn zip_of(name: &str) -> Vec<u8> {
    let raw = raw(name);
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    for (path, bytes) in &raw.files {
        writer
            .start_file(format!("{}/{path}", raw.kind.dir()), options)
            .unwrap();
        writer.write_all(bytes).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[test]
fn zip_loads_the_same_as_its_directory() {
    for name in ["weatherapi", "security-sharedflow"] {
        let bytes = zip_of(name);
        let directory = load_bundle(example(name)).unwrap();
        let from_bytes = load_from(&gw_bundle::ZipSource::from_bytes(bytes.clone())).unwrap();
        assert_eq!(from_bytes.content, directory.content);

        let path = scratch(&format!("zip-{name}")).join("bundle.zip");
        std::fs::write(&path, bytes).unwrap();
        assert_eq!(load_bundle(&path).unwrap().content, directory.content);
    }
}

#[test]
fn resources_are_loaded_and_shared_with_every_policy() {
    let mut raw = raw("weatherapi");
    raw.files
        .insert("resources/jsc/hello.js".into(), b"var a = 1;".to_vec());
    raw.files
        .insert("resources/xsl/strip.xml".into(), b"<not-config/>".to_vec());
    let bundle = load_from(&memory(raw)).unwrap();
    let proxy = bundle.as_proxy().unwrap();
    assert_eq!(proxy.resources["jsc/hello.js"], b"var a = 1;");
    assert_eq!(proxy.resources.len(), 2);
    assert_eq!(
        proxy.policies["EV-Location"].resources["jsc/hello.js"],
        b"var a = 1;"
    );
}

#[test]
fn a_bad_condition_fails_the_load_naming_file_and_element() {
    let mut raw = raw("weatherapi");
    edit(
        &mut raw,
        "proxies/default.xml",
        r#"request.verb != "OPTIONS""#,
        "request.verb = = 1 (",
    );
    let error = load_from(&memory(raw)).unwrap_err();
    assert!(matches!(error, LoadError::Model { .. }), "{error:?}");
    let text = error.to_string();
    assert!(text.contains("apiproxy/proxies/default.xml"), "{text}");
    assert!(
        text.contains("PreFlow") && text.contains("Condition"),
        "{text}"
    );
}

#[test]
fn a_malformed_file_fails_the_load_naming_the_file() {
    let mut raw = raw("weatherapi");
    raw.files.insert(
        "policies/Broken.xml".into(),
        b"<SpikeArrest name='x'>".to_vec(),
    );
    let text = load_from(&memory(raw)).unwrap_err().to_string();
    assert!(text.contains("apiproxy/policies/Broken.xml"), "{text}");
}

#[test]
fn a_directory_that_is_not_a_bundle_is_rejected() {
    let dir = scratch("not-a-bundle");
    std::fs::write(dir.join("readme.txt"), "hello").unwrap();
    assert!(matches!(
        load_bundle(&dir),
        Err(LoadError::NotABundle { .. })
    ));
    assert!(matches!(
        load_bundle(dir.join("missing")),
        Err(LoadError::Io { .. })
    ));
}
