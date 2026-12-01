use std::path::PathBuf;
use std::process::{Command, Output};

fn example(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn gateway(args: &[&str]) -> (Option<i32>, String) {
    let Output { status, stdout, .. } = Command::new(env!("CARGO_BIN_EXE_rust-gateway"))
        .args(args)
        .output()
        .expect("the binary runs");
    (status.code(), String::from_utf8(stdout).unwrap())
}

#[test]
fn validate_accepts_every_example_with_exit_code_0() {
    for name in [
        "weatherapi",
        "weatherapi-yaml",
        "security-sharedflow",
        "security-sharedflow-yaml",
    ] {
        let (code, out) = gateway(&["validate", example(name).to_str().unwrap()]);
        assert_eq!(code, Some(0), "{name}: {out}");
        assert!(out.contains("valid"), "{out}");
    }
    let (_, out) = gateway(&["validate", example("weatherapi").to_str().unwrap()]);
    assert!(out.contains("API proxy `weatherapi` revision 1"), "{out}");
}

#[test]
fn validate_prints_diagnostics_and_exits_1_for_a_broken_bundle() {
    let dir = scratch("cli-broken");
    let dir_arg = dir.to_str().unwrap();
    gateway(&[
        "convert",
        example("weatherapi").to_str().unwrap(),
        "--to",
        "xml",
        "--out",
        dir_arg,
    ]);
    std::fs::remove_file(dir.join("apiproxy/policies/EV-Location.xml")).unwrap();

    let (code, out) = gateway(&["validate", dir_arg]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("apiproxy/proxies/default.xml"), "{out}");
    assert!(out.contains("Flow[forecast]/Request/Step"), "{out}");
    assert!(out.contains("EV-Location"), "{out}");
}

#[test]
fn validate_exits_1_when_the_path_is_not_a_bundle() {
    let (code, out) = gateway(&["validate", scratch("cli-empty").to_str().unwrap()]);
    assert_eq!(code, Some(1));
    assert!(out.contains("not a bundle"), "{out}");
}

#[test]
fn convert_writes_the_yaml_twin_that_is_checked_in() {
    let out = scratch("cli-convert");
    let source = example("weatherapi");
    let args = [
        "convert",
        source.to_str().unwrap(),
        "--to",
        "yaml",
        "--out",
        out.to_str().unwrap(),
    ];
    let (code, text) = gateway(&args);
    assert_eq!(code, Some(0), "{text}");
    for file in [
        "weatherapi.yaml",
        "proxies/default.yaml",
        "policies/SA-RateLimit.yaml",
    ] {
        let written = std::fs::read_to_string(out.join("apiproxy").join(file)).unwrap();
        let checked_in = example("weatherapi-yaml").join("apiproxy").join(file);
        assert_eq!(
            written,
            std::fs::read_to_string(checked_in).unwrap(),
            "{file}"
        );
    }
}

#[test]
fn convert_rejects_an_unknown_format() {
    let source = example("weatherapi");
    let (code, _) = gateway(&[
        "convert",
        source.to_str().unwrap(),
        "--to",
        "json",
        "--out",
        "x",
    ]);
    assert_eq!(code, Some(2));
}

#[test]
fn validate_reports_a_policy_kind_the_gateway_does_not_have() {
    let dir = scratch("unknown-kind");
    let copy = dir.join("apiproxy");
    std::fs::create_dir_all(copy.join("policies")).unwrap();
    std::fs::create_dir_all(copy.join("proxies")).unwrap();
    let write = |path: &str, text: &str| std::fs::write(copy.join(path), text).unwrap();
    write("p.xml", "<APIProxy name=\"p\" revision=\"1\"/>");
    write("policies/X.xml", "<NoSuchPolicy name=\"X\"/>");
    write("proxies/default.xml", "<ProxyEndpoint name=\"default\"><PreFlow><Request><Step><Name>X</Name></Step></Request></PreFlow><HTTPProxyConnection><BasePath>/p</BasePath></HTTPProxyConnection><RouteRule name=\"r\"/></ProxyEndpoint>");
    let (code, out) = gateway(&["validate", dir.to_str().unwrap()]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("NoSuchPolicy"), "{out}");
}

fn compat(name: &str) -> String {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../compat");
    dir.join(name).to_str().unwrap().to_string()
}

#[test]
fn migrate_check_exits_0_for_a_bundle_that_works_unchanged() {
    let (code, out) = gateway(&["migrate-check", &compat("js-headers")]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("This bundle works unchanged."), "{out}");
}

/// A bundle whose Quota has `PreciseAtSecondsLevel`, an Apigee Edge
/// element nothing here reads.
fn bundle_with_an_unread_element() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let write = |path: &str, text: &str| {
        let file = dir.path().join("apiproxy").join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    write("p.xml", "<APIProxy name=\"p\"/>");
    write("policies/Q.xml", "<Quota name=\"Q\"><Allow count=\"1\"/><Interval>1</Interval><TimeUnit>hour</TimeUnit><PreciseAtSecondsLevel>true</PreciseAtSecondsLevel></Quota>");
    write("proxies/default.xml", "<ProxyEndpoint name=\"default\"><PreFlow><Request><Step><Name>Q</Name></Step></Request></PreFlow><HTTPProxyConnection><BasePath>/p</BasePath></HTTPProxyConnection><RouteRule name=\"r\"/></ProxyEndpoint>");
    dir
}

#[test]
fn migrate_check_names_what_is_not_supported_and_exits_1() {
    let dir = bundle_with_an_unread_element();
    let (code, out) = gateway(&["migrate-check", dir.path().to_str().unwrap()]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("Quota/PreciseAtSecondsLevel"), "{out}");
    assert!(out.contains("1 partially supported"), "{out}");
}

#[test]
fn validate_warns_about_elements_the_gateway_does_not_act_on() {
    let dir = bundle_with_an_unread_element();
    let (code, out) = gateway(&["validate", dir.path().to_str().unwrap()]);
    assert_eq!(code, Some(0), "a warning is not an error: {out}");
    assert!(out.contains("warning:"), "{out}");
    assert!(out.contains("Quota/PreciseAtSecondsLevel"), "{out}");
}
