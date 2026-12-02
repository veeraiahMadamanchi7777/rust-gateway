//! `<Authentication><AwsSigV4>`: what is refused when read, and what a
//! missing credential says when resolved (a variable's name, never a
//! value).

use gw_core::{Element, Value};
use gw_domain::sigv4::AwsSigV4;
use std::collections::HashMap;

fn element(name: &str, children: Vec<Element>) -> Element {
    let mut element = Element::new(name);
    element.children = children;
    element
}

fn with_ref(name: &str, variable: &str) -> Element {
    let mut element = Element::new(name);
    element.attrs.push(("ref".into(), variable.into()));
    element
}

fn text(name: &str, value: &str) -> Element {
    let mut element = Element::new(name);
    element.text = value.into();
    element
}

fn refs() -> AwsSigV4 {
    let sigv4 = element(
        "AwsSigV4",
        vec![
            text("Region", "eu-west-1"),
            text("Service", "lambda"),
            with_ref("AccessKeyId", "private.id"),
            with_ref("SecretAccessKey", "private.secret"),
            with_ref("SessionToken", "private.token"),
        ],
    );
    AwsSigV4::parse_authentication(&element("Authentication", vec![sigv4])).unwrap()
}

fn vars(pairs: &[(&str, &str)]) -> HashMap<String, Value> {
    let pairs = pairs.iter().map(|(n, v)| (n.to_string(), Value::from(*v)));
    pairs.collect()
}

fn no_environment(_: &str) -> Option<String> {
    None
}

#[test]
fn a_missing_secret_names_its_variable_and_an_empty_token_is_no_token() {
    let sigv4 = refs();
    let missing = vars(&[("private.id", "AKIDEXAMPLE")]);
    let error = sigv4.resolve(&missing, &no_environment).unwrap_err();
    assert_eq!(
        error,
        "the variable `private.secret` for <SecretAccessKey> is missing or empty"
    );
    let found = vars(&[
        ("private.id", "AKIDEXAMPLE"),
        ("private.secret", "SECRETVALUE"),
        ("private.token", ""),
    ]);
    let resolved = sigv4.resolve(&found, &no_environment).unwrap();
    assert_eq!(resolved.credentials.session_token, None);
    assert!(!format!("{resolved:?}").contains("SECRETVALUE"));
}

#[test]
fn the_environment_source_needs_the_key_id_and_the_secret() {
    let credentials = Element::new("Credentials");
    let mut credentials = credentials;
    credentials
        .attrs
        .push(("source".into(), "environment".into()));
    let children = vec![text("Region", "r"), text("Service", "s"), credentials];
    let sigv4 = AwsSigV4::parse(&element("AwsSigV4", children)).unwrap();
    let error = sigv4.resolve(&vars(&[]), &no_environment).unwrap_err();
    assert_eq!(
        error,
        "the environment variable AWS_ACCESS_KEY_ID is missing or empty"
    );
    let env = |name: &str| (name != "AWS_SESSION_TOKEN").then(|| format!("{name}-value"));
    let resolved = sigv4.resolve(&vars(&[]), &env).unwrap();
    assert_eq!(
        resolved.credentials.access_key_id,
        "AWS_ACCESS_KEY_ID-value"
    );
    assert_eq!(resolved.credentials.session_token, None);
}

#[test]
fn google_tokens_unknown_children_and_both_credential_forms_are_refused() {
    let google = element("Authentication", vec![Element::new("GoogleIDToken")]);
    let error = AwsSigV4::parse_authentication(&google).unwrap_err();
    assert!(error.contains("<GoogleIDToken> (Google authentication) is not supported"));
    let mut source = Element::new("Credentials");
    source.attrs.push(("source".into(), "environment".into()));
    let both = vec![
        text("Region", "r"),
        text("Service", "s"),
        source,
        with_ref("AccessKeyId", "x"),
    ];
    assert!(AwsSigV4::parse(&element("AwsSigV4", both)).is_err());
    let unknown = vec![
        text("Region", "r"),
        text("Service", "s"),
        text("Profile", "p"),
    ];
    let error = AwsSigV4::parse(&element("AwsSigV4", unknown)).unwrap_err();
    assert!(error.contains("<Profile> is not known"), "{error}");
}
