use crate::common::{fixture_policy, run, try_policy, var, World};
use gw_core::{Message, MessageContext, Value};

fn request(world: &World) -> MessageContext {
    let mut ctx = world.ctx(Message::request("POST", "/v1/weather/forecast"));
    ctx.set("extracted.user", "ada99");
    ctx
}

async fn threat(mut ctx: MessageContext) -> String {
    let policy = fixture_policy("regular_expression_protection/request.xml");
    let f = policy
        .execute(&mut ctx)
        .await
        .expect_err("a threat must be detected");
    let expected = (
        "ThreatDetected",
        "steps.regexprotection.ThreatDetected",
        400,
    );
    assert_eq!((f.name.as_str(), f.code.as_str(), f.status), expected);
    assert_eq!(
        var(&ctx, "regularexpressionprotection.REP-1.failed"),
        Value::Bool(true)
    );
    f.message
}

#[tokio::test]
async fn a_clean_request_passes() {
    let world = World::new();
    let mut ctx = request(&world);
    ctx.request
        .query
        .push(("query".into(), "sunny days".into()));
    ctx.set("extracted.user", "ada99");
    ctx.request.body = br#"{"store": {"book": [{"author": "Ada"}]}}"#.to_vec();
    let policy = fixture_policy("regular_expression_protection/request.xml");
    run(&policy, &mut ctx).await.unwrap();
}

#[tokio::test]
async fn each_part_of_the_request_is_screened() {
    let world = World::new();
    let mut path = request(&world);
    path.request.path = "/v1/weather/../../etc/passwd".into();
    assert!(threat(path).await.contains("URIPath"));

    let mut query = request(&world);
    query
        .request
        .query
        .push(("query".into(), "1; DROP TABLE users".into()));
    let message = threat(query).await;
    assert!(message.starts_with("Regular Expression Threat Detected in QueryParam: regex: "));
    assert!(message.ends_with("input: 1; DROP TABLE users"), "{message}");

    let mut header = request(&world);
    header.request.headers.set("x-comment", "<script src=x>");
    assert!(threat(header).await.contains("Header"));

    let mut form = request(&world);
    form.request.body = b"a=1&note=JavaScript%3Aalert(1)".to_vec();
    assert!(threat(form).await.contains("FormParam"));

    let mut variable = request(&world);
    variable.set("extracted.user", "ada; rm -rf");
    assert!(threat(variable).await.contains("Variable"));

    let mut payload = request(&world);
    let body = r#"{"store": {"book": [{"author": "Ada"}, {"author": "x'; drop  table b"}]}}"#;
    payload.request.body = body.as_bytes().to_vec();
    assert!(threat(payload).await.contains("JSONPayload"));
}

#[tokio::test]
async fn an_unresolved_variable_fails_unless_ignored() {
    let world = World::new();
    let strict = r#"<RegularExpressionProtection name="REP-1">
        <Variable name="missing"><Pattern>x</Pattern></Variable>
        </RegularExpressionProtection>"#;
    let f = crate::common::policy(strict)
        .execute(&mut request(&world))
        .await
        .unwrap_err();
    assert_eq!(f.code, "steps.regexprotection.VariableResolutionFailed");
    assert_eq!(f.message, "Failed to resolve variable missing");
    let lenient = strict.replace(
        "<Variable",
        "<IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables><Variable",
    );
    run(&crate::common::policy(&lenient), &mut request(&world))
        .await
        .unwrap();
}

#[test]
fn deployment_errors_carry_the_documented_names() {
    let cases = [
        ("", "NothingToEnforce"),
        ("<URIPath/>", "NoPatternsToEnforce"),
        ("<URIPath><Pattern>(unclosed</Pattern></URIPath>", "InvalidRegularExpression"),
        (
            "<JSONPayload><JSONPath><Expression></Expression><Pattern>x</Pattern></JSONPath></JSONPayload>",
            "EmptyJSONPathExpression",
        ),
        (
            "<JSONPayload><JSONPath><Expression>store</Expression><Pattern>x</Pattern></JSONPath></JSONPayload>",
            "JSONPathCompilationFailed",
        ),
    ];
    for (body, expected) in cases {
        let config = format!(
            r#"<RegularExpressionProtection name="REP-1">{body}</RegularExpressionProtection>"#
        );
        let message = try_policy(&config)
            .err()
            .expect("must be rejected")
            .to_string();
        assert!(message.contains(expected), "{expected}: {message}");
    }
}
