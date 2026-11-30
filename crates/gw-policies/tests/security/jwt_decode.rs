use crate::common::{fault, fixture, fixture_policy, named, policy, run, text, var, World};
use gw_core::{MessageContext, Value};

pub const SECRET: &str = "0123456789abcdef0123456789abcdef";

/// A request carrying the token in the `jwt` header.
pub fn with_token(world: &World, token: &str) -> MessageContext {
    let mut ctx = world.get();
    ctx.request.headers.set("jwt", token.trim());
    ctx.set("private.secretkey", SECRET);
    ctx
}

/// What decoding `fixtures/jwt/hs256.jwt` at the fake clock's start sets.
const DECODED: [(&str, &str); 19] = [
    ("claim.issuer", "https://issuer.example"),
    ("claim.subject", "ada"),
    ("claim.audience", r#"["weather","billing"]"#),
    ("claim.expiry", "1704070800000"),
    ("claim.issuedat", "1704067200000"),
    ("claim.notbefore", "1704067200000"),
    ("claim.role", "admin"),
    ("decoded.claim.sub", "ada"),
    ("decoded.claim.level", "3"),
    ("decoded.claim.iat", "1704067200"),
    ("decoded.header.alg", "HS256"),
    ("header.algorithm", "HS256"),
    ("header.type", "JWT"),
    ("header-json", r#"{"alg":"HS256","typ":"JWT"}"#),
    (
        "payload-claim-names",
        "[iss, sub, aud, iat, nbf, exp, role, level]",
    ),
    ("seconds_remaining", "3600"),
    ("time_remaining_formatted", "01:00:00.000"),
    ("expiry_formatted", "2024-01-01T01:00:00.000+0000"),
    ("is_expired", "false"),
];

#[tokio::test]
async fn decode_sets_the_documented_variables_without_verifying() {
    let world = World::new();
    let mut ctx = with_token(&world, &fixture("jwt/hs256.jwt"));
    run(&fixture_policy("jwt/decode.xml"), &mut ctx)
        .await
        .unwrap();
    for (name, value) in DECODED {
        let found = text(&ctx, &format!("jwt.JWT-Decode.{name}"));
        assert_eq!(found.as_deref(), Some(value), "{name}");
    }
    let payload = text(&ctx, "jwt.JWT-Decode.payload-json").unwrap();
    assert!(
        payload.starts_with(r#"{"iss":"https://issuer.example""#),
        "{payload}"
    );
    assert_eq!(
        var(&ctx, "jwt.JWT-Decode.valid"),
        Value::Null,
        "DecodeJWT does not set `valid`"
    );
}

#[tokio::test]
async fn by_default_the_token_is_the_bearer_token_of_the_authorization_header() {
    let world = World::new();
    let decode = policy(r#"<DecodeJWT name="JWT-Decode"/>"#);
    let mut ctx = world.get();
    let bearer = format!("Bearer {}", fixture("jwt/hs256.jwt").trim());
    ctx.request.headers.set("Authorization", &bearer);
    run(&decode, &mut ctx).await.unwrap();
    assert_eq!(
        text(&ctx, "jwt.JWT-Decode.claim.subject").as_deref(),
        Some("ada")
    );
}

#[tokio::test]
async fn a_missing_or_malformed_token_is_a_fault() {
    let world = World::new();
    let decode = fixture_policy("jwt/decode.xml");
    let mut ctx = world.get();
    let f = fault(&decode, &mut ctx).await;
    let code = "steps.jwt.FailedToResolveVariable";
    assert_eq!(named(&f), ("FailedToResolveVariable", code, 401));
    assert_eq!(var(&ctx, "JWT.failed"), Value::Bool(true));

    for token in ["not-a-jwt", "a.b.c", "e30.bm90LWpzb24.sig"] {
        let f = fault(&decode, &mut with_token(&world, token)).await;
        assert_eq!(
            named(&f),
            ("FailedToDecode", "steps.jwt.FailedToDecode", 401),
            "{token}"
        );
    }
}
