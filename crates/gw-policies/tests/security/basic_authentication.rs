use crate::common::{fault, fixture_policy, named, run, text, try_policy, var, World};
use gw_core::{Message, Value};

// "Aladdin:open sesame", the example of RFC 7617.
const ENCODED: &str = "Basic QWxhZGRpbjpvcGVuIHNlc2FtZQ==";

fn credentials(world: &World) -> gw_core::MessageContext {
    let mut request = Message::request("GET", "/");
    request.query.push(("username".into(), "Aladdin".into()));
    request
        .query
        .push(("password".into(), "open sesame".into()));
    world.ctx(request)
}

#[tokio::test]
async fn encode_writes_the_authorization_header() {
    let world = World::new();
    let mut ctx = credentials(&world);
    run(&fixture_policy("basic_authentication/encode.xml"), &mut ctx)
        .await
        .unwrap();
    assert_eq!(ctx.request.headers.get("Authorization"), Some(ENCODED));
}

#[tokio::test]
async fn encode_keeps_an_existing_value_unless_create_new_is_true() {
    let world = World::new();
    let mut ctx = credentials(&world);
    ctx.request.headers.set("Authorization", "Bearer abc");
    run(&fixture_policy("basic_authentication/encode.xml"), &mut ctx)
        .await
        .unwrap();
    assert_eq!(ctx.request.headers.get("Authorization"), Some("Bearer abc"));

    let overwrite = crate::common::fixture("basic_authentication/encode.xml")
        .replace("createNew=\"false\"", "createNew=\"true\"");
    run(&crate::common::policy(&overwrite), &mut ctx)
        .await
        .unwrap();
    assert_eq!(ctx.request.headers.get("Authorization"), Some(ENCODED));
}

#[tokio::test]
async fn decode_writes_user_and_password_to_their_variables() {
    let world = World::new();
    let mut ctx = world.get();
    ctx.request.headers.set("Authorization", ENCODED);
    run(&fixture_policy("basic_authentication/decode.xml"), &mut ctx)
        .await
        .unwrap();
    assert_eq!(ctx.request.headers.get("username"), Some("Aladdin"));
    assert_eq!(
        text(&ctx, "credentials.password").as_deref(),
        Some("open sesame")
    );
}

#[tokio::test]
async fn decode_rejects_a_source_that_is_not_basic_credentials() {
    let world = World::new();
    let policy = fixture_policy("basic_authentication/decode.xml");
    let code = "steps.basicauthentication.InvalidBasicAuthenticationSource";
    for header in ["Bearer abc", "Basic !!!", "Basic bm9jb2xvbg=="] {
        let mut ctx = world.get();
        ctx.request.headers.set("Authorization", header);
        let f = fault(&policy, &mut ctx).await;
        assert_eq!(
            named(&f),
            ("InvalidBasicAuthenticationSource", code, 500),
            "{header}"
        );
        assert_eq!(
            var(&ctx, "BasicAuthentication.BA-Decode.failed"),
            Value::Bool(true)
        );
    }
}

#[tokio::test]
async fn unresolved_variables_fail_unless_ignored() {
    let world = World::new();
    let policy = fixture_policy("basic_authentication/encode.xml");
    let f = policy.execute(&mut world.get()).await.unwrap_err();
    let code = "steps.basicauthentication.UnresolvedVariable";
    assert_eq!(
        (f.name.as_str(), f.code.as_str(), f.status),
        ("UnresolvedVariable", code, 500)
    );
    assert_eq!(
        f.message,
        "Unresolved variable : request.queryparam.username"
    );

    let decode = fixture_policy("basic_authentication/decode.xml");
    assert_eq!(
        named(&fault(&decode, &mut world.get()).await),
        ("UnresolvedVariable", code, 500)
    );

    let lenient = crate::common::fixture("basic_authentication/decode.xml")
        .replace(">false</Ignore", ">true</Ignore");
    run(&crate::common::policy(&lenient), &mut world.get())
        .await
        .unwrap();
}

#[test]
fn required_elements_are_checked_at_deployment() {
    let cases = [
        (
            "<Operation>Encode</Operation><Password ref=\"p\"/><AssignTo>a</AssignTo>",
            "UserNameRequired",
        ),
        (
            "<Operation>Encode</Operation><User ref=\"u\"/><AssignTo>a</AssignTo>",
            "PasswordRequired",
        ),
        (
            "<Operation>Encode</Operation><User ref=\"u\"/><Password ref=\"p\"/>",
            "AssignToRequired",
        ),
        (
            "<Operation>Decode</Operation><User ref=\"u\"/><Password ref=\"p\"/>",
            "SourceRequired",
        ),
    ];
    for (body, expected) in cases {
        let config = format!(r#"<BasicAuthentication name="BA-1">{body}</BasicAuthentication>"#);
        let message = try_policy(&config)
            .err()
            .expect("must be rejected")
            .to_string();
        assert!(message.contains(expected), "{expected}: {message}");
    }
}
