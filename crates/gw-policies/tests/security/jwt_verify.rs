use crate::common::{fault, fixture, fixture_policy, named, policy, run, text, var, World};
use crate::jwt_decode::with_token;
use gw_core::Value;
use std::time::Duration;

fn rejected(name: &'static str) -> (String, String, u16) {
    (name.to_string(), format!("steps.jwt.{name}"), 401)
}

#[tokio::test]
async fn a_valid_hs256_token_passes_and_sets_valid() {
    let world = World::new();
    let mut ctx = with_token(&world, &fixture("jwt/hs256.jwt"));
    run(&fixture_policy("jwt/verify_hs256.xml"), &mut ctx)
        .await
        .unwrap();
    assert_eq!(var(&ctx, "jwt.JWT-Verify.valid"), Value::Bool(true));
    assert_eq!(
        text(&ctx, "jwt.JWT-Verify.claim.subject").as_deref(),
        Some("ada")
    );
    assert_eq!(
        text(&ctx, "jwt.JWT-Verify.decoded.claim.role").as_deref(),
        Some("admin")
    );
}

#[tokio::test]
async fn a_wrong_key_or_a_changed_token_is_an_invalid_token() {
    let world = World::new();
    let verify = fixture_policy("jwt/verify_hs256.xml");
    let mut ctx = with_token(&world, &fixture("jwt/hs256.jwt"));
    ctx.set("private.secretkey", "another-secret-of-thirty-two-bytes!");
    assert_eq!(fault(&verify, &mut ctx).await, rejected("InvalidToken"));
    assert_eq!(var(&ctx, "JWT.failed"), Value::Bool(true));

    let token = fixture("jwt/hs256.jwt");
    let (head, signature) = token.trim().rsplit_once('.').unwrap();
    let forged = format!("{head}.{}", signature.to_ascii_uppercase());
    assert_eq!(
        fault(&verify, &mut with_token(&world, &forged)).await,
        rejected("InvalidToken")
    );
}

#[tokio::test]
async fn expiry_and_not_before_are_checked_against_the_clock() {
    let world = World::new();
    let verify = fixture_policy("jwt/verify_hs256.xml");
    let token = fixture("jwt/hs256.jwt");
    world.clock.advance(Duration::from_secs(3601));
    let f = fault(&verify, &mut with_token(&world, &token)).await;
    assert_eq!(f, rejected("TokenExpired"));

    let allowing = fixture("jwt/verify_hs256.xml").replace(
        "</VerifyJWT>",
        "<TimeAllowance>30s</TimeAllowance></VerifyJWT>",
    );
    run(&policy(&allowing), &mut with_token(&world, &token))
        .await
        .unwrap();

    // A second world whose clock is one minute before the token's nbf.
    let early = World::new();
    let config = fixture("jwt/generate_hs256.xml").replace("<Id/>", "<NotBefore>1m</NotBefore>");
    let mut ctx = with_token(&early, "");
    run(&policy(&config), &mut ctx).await.unwrap();
    let token = text(&ctx, "generated.jwt").unwrap();
    let lenient = r#"<VerifyJWT name="JWT-Verify"><Algorithm>HS256</Algorithm>
        <Source>request.header.jwt</Source>
        <SecretKey><Value ref="private.secretkey"/></SecretKey></VerifyJWT>"#;
    let f = fault(&policy(lenient), &mut with_token(&early, &token)).await;
    assert_eq!(f, rejected("TokenNotYetValid"));
}

#[tokio::test]
async fn issuer_subject_audience_and_claims_must_match() {
    let world = World::new();
    let token = fixture("jwt/hs256.jwt");
    let config = fixture("jwt/verify_hs256.xml");
    let cases = [
        (
            "https://issuer.example<",
            "https://other.example<",
            "JwtIssuerMismatch",
        ),
        (">weather<", ">payments<", "JwtAudienceMismatch"),
        (">admin<", ">guest<", "InvalidClaim"),
        (">3<", ">4<", "InvalidClaim"),
        ("name=\"role\"", "name=\"missing\"", "InvalidClaim"),
    ];
    for (from, to, expected) in cases {
        let changed = policy(&config.replace(from, to));
        let f = fault(&changed, &mut with_token(&world, &token)).await;
        assert_eq!(f, rejected(expected), "{to}");
    }
    let mut ctx = with_token(&world, &token);
    ctx.set("expected.subject", "grace");
    let f = fault(&fixture_policy("jwt/verify_hs256.xml"), &mut ctx).await;
    assert_eq!(f, rejected("JwtSubjectMismatch"));
}

#[tokio::test]
async fn the_token_algorithm_must_be_the_configured_one() {
    let world = World::new();
    let rs256_only = fixture("jwt/verify_hs256.xml").replace(">HS256<", ">HS512, HS384<");
    let f = fault(
        &policy(&rs256_only),
        &mut with_token(&world, &fixture("jwt/hs256.jwt")),
    )
    .await;
    assert_eq!(f, rejected("AlgorithmMismatch"));
}

#[tokio::test]
async fn rs256_tokens_verify_with_a_public_key_or_a_jwks() {
    let world = World::new();
    let token = fixture("jwt/rs256.jwt");
    let mut ctx = with_token(&world, "");
    ctx.request
        .headers
        .set("Authorization", &format!("Bearer {}", token.trim()));
    ctx.set("public.key", fixture("jwt/public.pem"));
    ctx.set("public.jwks", fixture("jwt/jwks.json"));
    run(&fixture_policy("jwt/verify_rs256.xml"), &mut ctx)
        .await
        .unwrap();
    run(&fixture_policy("jwt/verify_jwks.xml"), &mut ctx)
        .await
        .unwrap();
    assert_eq!(
        text(&ctx, "jwt.JWT-Verify.header.kid").as_deref(),
        Some("key-1")
    );

    let jwks = fixture("jwt/jwks.json").replace("key-1", "key-2");
    ctx.set("public.jwks", jwks);
    let f = fault(&fixture_policy("jwt/verify_jwks.xml"), &mut ctx).await;
    assert_eq!(
        named(&f),
        ("NoMatchingPublicKey", "steps.jwt.NoMatchingPublicKey", 401)
    );
}
