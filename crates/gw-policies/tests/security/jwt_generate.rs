use crate::common::{fault, fixture, fixture_policy, run, text, World};
use crate::jwt_decode::with_token;
use gw_core::MessageContext;

async fn generated(world: &World) -> MessageContext {
    let mut ctx = with_token(world, "");
    ctx.set("user.id", "ada");
    ctx.set("user.role", "admin");
    run(&fixture_policy("jwt/generate_hs256.xml"), &mut ctx)
        .await
        .unwrap();
    ctx
}

#[tokio::test]
async fn a_generated_token_carries_the_configured_claims_and_headers() {
    let world = World::new();
    let mut ctx = generated(&world).await;
    let token = text(&ctx, "generated.jwt").unwrap();
    ctx.request.headers.set("jwt", &token);
    run(&fixture_policy("jwt/decode.xml"), &mut ctx)
        .await
        .unwrap();
    let jwt = |name: &str| text(&ctx, &format!("jwt.JWT-Decode.{name}"));
    assert_eq!(jwt("decoded.claim.sub").as_deref(), Some("ada"));
    assert_eq!(
        jwt("decoded.claim.iss").as_deref(),
        Some("https://issuer.example")
    );
    assert_eq!(
        jwt("decoded.claim.aud").as_deref(),
        Some(r#"["weather","billing"]"#)
    );
    assert_eq!(jwt("decoded.claim.iat").as_deref(), Some("1704067200"));
    assert_eq!(jwt("decoded.claim.exp").as_deref(), Some("1704070800"));
    assert_eq!(jwt("decoded.claim.role").as_deref(), Some("admin"));
    assert_eq!(jwt("decoded.claim.level").as_deref(), Some("3"));
    assert_eq!(jwt("decoded.claim.beta").as_deref(), Some("true"));
    assert_eq!(
        jwt("decoded.claim.scopes").as_deref(),
        Some(r#"["read","write"]"#)
    );
    assert_eq!(
        jwt("decoded.claim.jti").map(|id| id.len()),
        Some(36),
        "a generated UUID"
    );
    assert_eq!(jwt("header.kid").as_deref(), Some("hs-key-1"));
    assert_eq!(jwt("decoded.header.x-tenant").as_deref(), Some("acme"));
    assert_eq!(jwt("header.type").as_deref(), Some("JWT"));
}

#[tokio::test]
async fn a_generated_token_is_accepted_by_verify_jwt() {
    let world = World::new();
    let mut ctx = generated(&world).await;
    let token = text(&ctx, "generated.jwt").unwrap();
    ctx.request.headers.set("jwt", &token);
    run(&fixture_policy("jwt/verify_hs256.xml"), &mut ctx)
        .await
        .unwrap();
}

#[tokio::test]
async fn rs256_signs_with_a_private_key_into_the_default_variable() {
    let world = World::new();
    let mut ctx = world.get();
    ctx.set("private.privatekey", fixture("jwt/private.pem"));
    ctx.set("public.key", fixture("jwt/public.pem"));
    run(&fixture_policy("jwt/generate_rs256.xml"), &mut ctx)
        .await
        .unwrap();
    let token = text(&ctx, "jwt.JWT-Generate.generated_jwt").unwrap();
    ctx.request
        .headers
        .set("Authorization", &format!("Bearer {token}"));
    run(&fixture_policy("jwt/verify_rs256.xml"), &mut ctx)
        .await
        .unwrap();
    let expiry = text(&ctx, "jwt.JWT-Verify.decoded.claim.exp");
    assert_eq!(
        expiry.as_deref(),
        Some("1704067500"),
        "ExpiresIn without a unit is seconds"
    );
}

#[tokio::test]
async fn unusable_keys_raise_the_documented_faults() {
    let world = World::new();
    let hs256 = fixture_policy("jwt/generate_hs256.xml");
    let mut ctx = world.get();
    let f = fault(&hs256, &mut ctx).await;
    assert_eq!((f.0.as_str(), f.2), ("InvalidSecretKey", 401));
    ctx.set("private.secretkey", "too-short");
    let f = fault(&hs256, &mut ctx).await;
    assert_eq!(f.1, "steps.jwt.InsufficientKeyLength");

    let mut ctx = world.get();
    ctx.set(
        "private.privatekey",
        "-----BEGIN PRIVATE KEY-----\nnope\n-----END PRIVATE KEY-----",
    );
    let f = fault(&fixture_policy("jwt/generate_rs256.xml"), &mut ctx).await;
    assert_eq!(f.1, "steps.jwt.InvalidPrivateKey");
}
