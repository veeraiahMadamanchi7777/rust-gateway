use crate::common::{fault, fixture_policy, named, run, text, try_policy, var, World};
use gw_core::{Message, MessageContext, Value};

// From the HMAC reference page: key "Secret123", message "abc".
const EXPECTED: &str = "a7938720fe5749d31076e6961360364c0cd271443f1b580779932c244293bc94";

fn posting(world: &World, body: &str) -> MessageContext {
    let mut request = Message::request("POST", "/");
    request.body = body.as_bytes().to_vec();
    world.ctx(request)
}

#[tokio::test]
async fn computes_the_hmac_into_the_output_variable() {
    let world = World::new();
    let mut ctx = posting(&world, "abc");
    ctx.set("private.secretkey", "Secret123");
    run(&fixture_policy("hmac/compute.xml"), &mut ctx)
        .await
        .unwrap();
    assert_eq!(text(&ctx, "computed.hmac").as_deref(), Some(EXPECTED));
    assert_eq!(text(&ctx, "hmac.HMAC-1.message").as_deref(), Some("abc"));
    assert_eq!(
        text(&ctx, "hmac.HMAC-1.outputencoding").as_deref(),
        Some("hex")
    );
}

#[tokio::test]
async fn verifies_a_value_and_rejects_a_mismatch() {
    let world = World::new();
    let verify = fixture_policy("hmac/verify.xml");
    let ctx_with = |signature: &str| {
        let mut ctx = world.get();
        ctx.set("private.secretkey", "U2VjcmV0MTIz"); // base64 of Secret123
        ctx.set("payload", "abc");
        ctx.request.headers.set("signature", signature);
        ctx
    };
    let mut ctx = ctx_with(EXPECTED);
    run(&verify, &mut ctx).await.unwrap();
    // Without <Output>, the default variable holds a base64 value.
    let output = text(&ctx, "hmac.HMAC-1.output").unwrap();
    assert_eq!(output, "p5OHIP5XSdMQduaWE2A2TAzScUQ/G1gHeZMsJEKTvJQ=");

    let mut ctx = ctx_with(&EXPECTED.replace('a', "b"));
    let f = fault(&verify, &mut ctx).await;
    let code = "steps.hmac.HmacVerificationFailed";
    assert_eq!(named(&f), ("HmacVerificationFailed", code, 401));
    assert_eq!(var(&ctx, "hmac.HMAC-1.failed"), Value::Bool(true));
}

#[tokio::test]
async fn missing_inputs_raise_the_documented_faults() {
    let world = World::new();
    let compute = fixture_policy("hmac/compute.xml");
    let unresolved = ("UnresolvedVariable", "steps.hmac.UnresolvedVariable", 401);
    assert_eq!(
        named(&fault(&compute, &mut posting(&world, "abc")).await),
        unresolved
    );

    let mut ctx = posting(&world, "abc");
    ctx.set("private.secretkey", "");
    let empty = ("EmptySecretKey", "steps.hmac.EmptySecretKey", 401);
    assert_eq!(named(&fault(&compute, &mut ctx).await), empty);

    let verify = fixture_policy("hmac/verify.xml");
    let mut ctx = world.get();
    ctx.set("private.secretkey", "U2VjcmV0MTIz");
    ctx.set("payload", "abc");
    ctx.request.headers.set("signature", "");
    let f = fault(&verify, &mut ctx).await;
    let empty = (
        "EmptyVerificationValue",
        "steps.hmac.EmptyVerificationValue",
        401,
    );
    assert_eq!(named(&f), empty);
    ctx.remove("payload");
    assert_eq!(named(&fault(&verify, &mut ctx).await), unresolved);
}

#[test]
fn deployment_errors_carry_the_documented_names() {
    let key = "<SecretKey ref=\"private.k\"/>";
    let cases = [
        (
            format!("<Algorithm>SHA-999</Algorithm>{key}<Message>m</Message>"),
            "InvalidValueForElement",
        ),
        (
            format!("{key}<Message>m</Message>"),
            "MissingConfigurationElement",
        ),
        (
            "<Algorithm>SHA-256</Algorithm><Message>m</Message>".to_string(),
            "MissingConfigurationElement",
        ),
        (
            "<Algorithm>SHA-256</Algorithm><SecretKey>hunter2</SecretKey><Message>m</Message>"
                .to_string(),
            "InvalidSecretInConfig",
        ),
        (
            "<Algorithm>SHA-256</Algorithm><SecretKey ref=\"my.key\"/><Message>m</Message>"
                .to_string(),
            "InvalidVariableName",
        ),
    ];
    for (body, expected) in cases {
        let config = format!(r#"<HMAC name="HMAC-1">{body}</HMAC>"#);
        let message = try_policy(&config)
            .err()
            .expect("must be rejected")
            .to_string();
        assert!(message.contains(expected), "{expected}: {message}");
    }
}
