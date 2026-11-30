use crate::common::{policy, try_policy};

const SECRET: &str = "<SecretKey><Value ref=\"private.k\"/></SecretKey>";

fn rejection(config: &str) -> String {
    try_policy(config)
        .err()
        .expect("must be rejected")
        .to_string()
}

fn assert_rejected(cases: &[(String, &str)]) {
    for (body, expected) in cases {
        let message = rejection(&format!(
            r#"<GenerateJWT name="JWT-1">{body}</GenerateJWT>"#
        ));
        assert!(message.contains(expected), "{expected}: {message}");
    }
}

#[test]
fn algorithm_and_key_errors_carry_the_documented_names() {
    let hs256 = "<Algorithm>HS256</Algorithm>";
    assert_rejected(&[
        (
            format!("<Algorithm>XS256</Algorithm>{SECRET}"),
            "InvalidValueForElement",
        ),
        (hs256.to_string(), "MissingConfigurationElement"),
        (
            format!("<Algorithm>RS256</Algorithm>{SECRET}"),
            "InvalidConfigurationForActionAndAlgorithm",
        ),
        (format!("{hs256}<SecretKey/>"), "InvalidKeyConfiguration"),
        (
            format!("{hs256}<SecretKey><Value/></SecretKey>"),
            "EmptyElementForKeyConfiguration",
        ),
        (
            format!("{hs256}<SecretKey><Value ref=\"my.key\"/></SecretKey>"),
            "InvalidVariableNameForSecret",
        ),
    ]);
}

#[test]
fn additional_claim_errors_carry_the_documented_names() {
    let claim = |c: &str| {
        format!("<Algorithm>HS256</Algorithm>{SECRET}<AdditionalClaims>{c}</AdditionalClaims>")
    };
    assert_rejected(&[
        (
            claim("<Claim name=\"iss\">x</Claim>"),
            "InvalidNameForAdditionalClaim",
        ),
        (claim("<Claim>x</Claim>"), "MissingNameForAdditionalClaim"),
        (
            claim("<Claim name=\"a\" type=\"date\">x</Claim>"),
            "InvalidTypeForAdditionalClaim",
        ),
        (
            claim("<Claim name=\"a\" array=\"maybe\">x</Claim>"),
            "InvalidValueOfArrayAttribute",
        ),
    ]);
}

#[test]
fn an_empty_source_is_rejected_and_no_source_is_fine() {
    let message = rejection(r#"<DecodeJWT name="JWT-1"><Source></Source></DecodeJWT>"#);
    assert!(message.contains("InvalidEmptyElement"), "{message}");
    let _ = policy(r#"<DecodeJWT name="JWT-1"/>"#);
}
