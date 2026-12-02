//! The signer as the gateway uses it (`Options::GATEWAY`): which headers
//! it adds and signs, the `Host` it derives from the URL, and the time
//! format. The algorithm itself is checked in `sigv4_suite.rs`.

use gw_core::Headers;
use gw_domain::sigv4::{amz_date, Credentials, Options, Request, Signer};
use std::time::{Duration, UNIX_EPOCH};

fn credentials(token: Option<&str>) -> Credentials {
    Credentials {
        access_key_id: "AKIDEXAMPLE".into(),
        secret_access_key: "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY".into(),
        session_token: token.map(str::to_string),
    }
}

fn sign(url: &str, headers: &mut Headers, token: Option<&str>) -> String {
    let credentials = credentials(token);
    let signer = Signer {
        credentials: &credentials,
        region: "eu-west-1",
        service: "lambda",
        options: Options::GATEWAY,
    };
    let request = Request {
        method: "POST",
        url,
        headers,
        body: b"{}",
    };
    let signed = signer.sign(request, UNIX_EPOCH + Duration::from_secs(1_440_938_160));
    signed.canonical_request
}

#[test]
fn only_host_content_type_and_amz_headers_are_signed() {
    let mut headers = Headers::default();
    headers.add("Content-Type", "application/json");
    headers.add("User-Agent", "curl/8");
    headers.add("Content-Length", "2");
    headers.add("X-Amz-Target", "AWSEvents.PutEvents");
    let url = "https://lambda.eu-west-1.amazonaws.com:443/2015-03-31/functions/orders/invocations";
    let canonical = sign(url, &mut headers, Some("TOKEN"));
    let signed =
        "content-type;host;x-amz-content-sha256;x-amz-date;x-amz-security-token;x-amz-target";
    assert!(canonical.ends_with(&format!(
        "\n{signed}\n44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
    )));
    assert_eq!(headers.get("host"), Some("lambda.eu-west-1.amazonaws.com"));
    assert_eq!(headers.get("x-amz-date"), Some("20150830T123600Z"));
    assert_eq!(headers.get("x-amz-security-token"), Some("TOKEN"));
    let authorization = headers.get("authorization").unwrap();
    assert!(authorization.starts_with(
        "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/eu-west-1/lambda/aws4_request, "
    ));
    assert!(authorization.contains(&format!("SignedHeaders={signed}, Signature=")));
}

#[test]
fn a_host_header_already_set_is_kept_and_a_port_that_is_not_the_default_is_kept() {
    let mut headers = Headers::default();
    sign("http://127.0.0.1:8080/x", &mut headers, None);
    assert_eq!(headers.get("host"), Some("127.0.0.1:8080"));
    assert_eq!(headers.get("x-amz-security-token"), None);
    let mut headers = Headers::default();
    headers.add("Host", "orders.example.com");
    sign("http://127.0.0.1:8080/x", &mut headers, None);
    assert_eq!(headers.get_all("host"), ["orders.example.com"]);
}

#[test]
fn the_path_as_sent_is_encoded_once_more() {
    let mut headers = Headers::default();
    let url = "https://lambda.eu-west-1.amazonaws.com/2015-03-31/functions/a%3Ab/invocations?Qualifier=v%201";
    let canonical = sign(url, &mut headers, None);
    let mut lines = canonical.lines().skip(1);
    assert_eq!(
        lines.next(),
        Some("/2015-03-31/functions/a%253Ab/invocations")
    );
    assert_eq!(lines.next(), Some("Qualifier=v%201"));
}

#[test]
fn a_second_signing_replaces_the_first() {
    let mut headers = Headers::default();
    sign("https://example.amazonaws.com/", &mut headers, Some("T"));
    sign("https://example.amazonaws.com/", &mut headers, Some("T"));
    for name in [
        "authorization",
        "x-amz-date",
        "x-amz-security-token",
        "host",
    ] {
        assert_eq!(headers.get_all(name).len(), 1, "{name}");
    }
}

#[test]
fn credentials_debug_shows_neither_the_secret_nor_the_token() {
    let shown = format!("{:?}", credentials(Some("SESSIONTOKEN")));
    assert!(shown.contains("AKIDEXAMPLE"));
    assert!(!shown.contains("EXAMPLEKEY") && !shown.contains("SESSIONTOKEN"));
}

#[test]
fn amz_date_is_utc_across_leap_days_and_the_epoch() {
    let at = |secs| amz_date(UNIX_EPOCH + Duration::from_secs(secs));
    assert_eq!(at(0).0, "19700101T000000Z");
    assert_eq!(at(951_868_799).0, "20000229T235959Z");
    assert_eq!(at(951_868_800).1, "20000301");
    assert_eq!(at(1_440_938_160).0, "20150830T123600Z");
}
