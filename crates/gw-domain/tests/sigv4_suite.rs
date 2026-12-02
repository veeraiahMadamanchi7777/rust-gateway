//! The signer against AWS's signing test suite: the header-signed cases
//! of `aws-signing-test-suite/v4` in `awslabs/aws-c-auth` (`tests/`),
//! copied as data into `data/sigv4-suite.json` (request, credentials,
//! time, options from each case's `context.json`, and the expected
//! canonical request, string to sign, signature and `Authorization`).
//!
//! Skipped: `post-sts-header-after` (`omit_session_token`: the token is
//! added after signing and not covered; this signer always signs it).

use gw_core::Headers;
use gw_domain::sigv4::{Credentials, Options, Request, SignedHeaders, Signer};
use serde_json::Value;
use std::time::{Duration, UNIX_EPOCH};

const SUITE: &str = include_str!("data/sigv4-suite.json");

/// 2015-08-30T12:36:00Z, every case's `timestamp`.
const SUITE_TIME: u64 = 1_440_938_160;

fn text<'a>(case: &'a Value, name: &str) -> &'a str {
    case[name].as_str().unwrap_or_default()
}

fn credentials(case: &Value) -> Credentials {
    Credentials {
        access_key_id: text(case, "access_key_id").into(),
        secret_access_key: text(case, "secret_access_key").into(),
        session_token: case["session_token"].as_str().map(str::to_string),
    }
}

fn headers(case: &Value) -> Headers {
    let mut headers = Headers::default();
    for pair in case["headers"].as_array().into_iter().flatten() {
        headers.add(pair[0].as_str().unwrap(), pair[1].as_str().unwrap());
    }
    headers
}

/// The mismatches of one case, empty when it passes.
fn run(case: &Value) -> Vec<String> {
    assert_eq!(text(case, "timestamp"), "2015-08-30T12:36:00Z");
    let credentials = credentials(case);
    let signer = Signer {
        credentials: &credentials,
        region: text(case, "region"),
        service: text(case, "service"),
        options: Options {
            normalize_path: case["normalize"].as_bool().unwrap(),
            content_sha256_header: case["sign_body"].as_bool().unwrap(),
            signed_headers: SignedHeaders::All,
        },
    };
    let mut headers = headers(case);
    let request = Request {
        method: text(case, "method"),
        url: text(case, "target"),
        headers: &mut headers,
        body: text(case, "body").as_bytes(),
    };
    let signed = signer.sign(request, UNIX_EPOCH + Duration::from_secs(SUITE_TIME));
    let checks = [
        ("canonical_request", signed.canonical_request.as_str()),
        ("string_to_sign", signed.string_to_sign.as_str()),
        ("signature", signed.signature.as_str()),
        ("authorization", headers.get("authorization").unwrap_or("")),
    ];
    let wrong = checks
        .into_iter()
        .filter(|(name, got)| text(case, name) != *got);
    let name = text(case, "name");
    wrong
        .map(|(field, got)| format!("{name}: {field}\n got: {got:?}\nwant: {:?}", case[field]))
        .collect()
}

#[test]
fn the_signer_passes_aws_signing_test_suite() {
    let suite: Value = serde_json::from_str(SUITE).unwrap();
    let cases = suite["cases"].as_array().unwrap();
    let skipped = |case: &&Value| case["omit_session_token"].as_bool() == Some(true);
    let (skip, run_cases): (Vec<&Value>, Vec<&Value>) = cases.iter().partition(skipped);
    let names: Vec<&str> = skip.iter().map(|c| text(c, "name")).collect();
    assert_eq!(names, ["post-sts-header-after"]);
    let failures: Vec<String> = run_cases.iter().flat_map(|c| run(c)).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    assert_eq!(run_cases.len(), 37);
}
