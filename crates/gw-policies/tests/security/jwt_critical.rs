//! The `crit` header: GenerateJWT `<CriticalHeaders>` writes it, VerifyJWT
//! fails with `UnhandledCriticalHeader` for a name not in `<KnownHeaders>`
//! unless `<IgnoreCriticalHeaders>` is true.
//! Apigee: reference/policies/generate-jwt-policy (CriticalHeaders),
//! reference/policies/verify-jwt-policy (KnownHeaders, IgnoreCriticalHeaders).

use crate::common::{fault, fixture, policy, run, text, World};
use crate::jwt_decode::with_token;
use gw_kit::JwtCodec;
use serde_json::json;

const VERIFY: &str = r#"<VerifyJWT name="JWT-Verify"><Algorithm>HS256</Algorithm>
    <Source>request.header.jwt</Source>
    <SecretKey><Value ref="private.secretkey"/></SecretKey>EXTRA</VerifyJWT>"#;

fn verify(extra: &str) -> String {
    VERIFY.replace("EXTRA", extra)
}

async fn token(world: &World, critical: &str) -> String {
    let config = fixture("jwt/generate_hs256.xml").replace("<Id/>", critical);
    let mut ctx = with_token(world, "");
    ctx.set("headers.critical", "x-tenant,x-region");
    run(&policy(&config), &mut ctx).await.unwrap();
    text(&ctx, "generated.jwt").unwrap()
}

#[tokio::test]
async fn generate_writes_the_crit_header_from_a_list_or_a_variable() {
    let world = World::new();
    let literal = token(
        &world,
        "<CriticalHeaders>x-tenant, x-other</CriticalHeaders>",
    )
    .await;
    let header = JwtCodec::decode(&literal).unwrap().header;
    assert_eq!(header.get("crit"), Some(&json!(["x-tenant", "x-other"])));
    let referenced = token(&world, r#"<CriticalHeaders ref="headers.critical"/>"#).await;
    let header = JwtCodec::decode(&referenced).unwrap().header;
    assert_eq!(header.get("crit"), Some(&json!(["x-tenant", "x-region"])));
    let none = token(&world, "<Id/>").await;
    assert!(JwtCodec::decode(&none)
        .unwrap()
        .header
        .get("crit")
        .is_none());
}

#[tokio::test]
async fn verify_needs_every_crit_name_in_known_headers() {
    let world = World::new();
    let jwt = token(&world, "<CriticalHeaders>x-tenant</CriticalHeaders>").await;
    let f = fault(&policy(&verify("")), &mut with_token(&world, &jwt)).await;
    let expected = "steps.jwt.UnhandledCriticalHeader";
    assert_eq!((f.1.as_str(), f.2), (expected, 401));
    let other = verify("<KnownHeaders>x-other</KnownHeaders>");
    let f = fault(&policy(&other), &mut with_token(&world, &jwt)).await;
    assert_eq!(f.1, expected);
    let superset = verify("<KnownHeaders>x-other, x-tenant</KnownHeaders>");
    run(&policy(&superset), &mut with_token(&world, &jwt))
        .await
        .unwrap();
    let referenced = verify(r#"<KnownHeaders ref="known.headers"/>"#);
    let mut ctx = with_token(&world, &jwt);
    ctx.set("known.headers", "x-tenant");
    run(&policy(&referenced), &mut ctx).await.unwrap();
    let ignoring = verify("<IgnoreCriticalHeaders>true</IgnoreCriticalHeaders>");
    run(&policy(&ignoring), &mut with_token(&world, &jwt))
        .await
        .unwrap();
}
