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
    ctx.request.headers.set("Content-Type", "application/json");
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
    let form_type = "application/x-www-form-urlencoded";
    form.request.headers.set("Content-Type", form_type);
    form.request.body = b"a=1&note=JavaScript%3Aalert(1)".to_vec();
    assert!(threat(form).await.contains("FormParam"));

    let mut variable = request(&world);
    variable.set("extracted.user", "ada; rm -rf");
    assert!(threat(variable).await.contains("Variable"));

    let mut payload = request(&world);
    let body = r#"{"store": {"book": [{"author": "Ada"}, {"author": "x'; drop  table b"}]}}"#;
    payload.request.body = body.as_bytes().to_vec();
    payload
        .request
        .headers
        .set("Content-Type", "application/json");
    assert!(threat(payload).await.contains("JSONPayload"));
}

/// The page: a payload element applies only to a message whose
/// Content-Type is of its kind, and form parameters only to a form.
#[tokio::test]
async fn a_payload_of_another_content_type_is_not_screened() {
    let world = World::new();
    let policy = fixture_policy("regular_expression_protection/request.xml");
    let mut json = request(&world);
    json.request.body = br#"{"store": {"book": [{"author": "drop table b"}]}}"#.to_vec();
    run(&policy, &mut json).await.unwrap();
    let mut form = request(&world);
    form.request.headers.set("Content-Type", "text/plain");
    form.request.body = b"note=javascript:alert(1)".to_vec();
    run(&policy, &mut form).await.unwrap();
}

const XML: &str = r#"<RegularExpressionProtection name="REP-1">
    <XMLPayload>
      <Namespaces><Namespace prefix="apigee">http://www.apigee.com</Namespace></Namespaces>
      <XPath><Expression>//apigee:User/@id</Expression><Type>TYPE</Type>
        <Pattern>^evil$</Pattern></XPath>
    </XMLPayload></RegularExpressionProtection>"#;

async fn xml_outcome(kind: &str, body: &str) -> Option<String> {
    let world = World::new();
    let mut ctx = request(&world);
    ctx.request.headers.set("Content-Type", "text/xml");
    ctx.request.body = body.as_bytes().to_vec();
    let policy = crate::common::policy(&XML.replace("TYPE", kind));
    policy.execute(&mut ctx).await.err().map(|f| f.name)
}

#[tokio::test]
async fn nodeset_screens_every_node_and_string_only_the_first() {
    let body = r#"<G xmlns="http://www.apigee.com"><User id="ok"/><User id="evil"/></G>"#;
    let threat = Some("ThreatDetected".to_string());
    assert_eq!(xml_outcome("nodeset", body).await, threat);
    assert_eq!(xml_outcome("string", body).await, None);
    let first = body.replace("\"ok\"", "\"evil\"");
    assert_eq!(xml_outcome("string", &first).await, threat);
    let broken = Some("ExecutionFailed".to_string());
    assert_eq!(xml_outcome("string", "<G><User></G>").await, broken);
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

fn xpath(namespaces: &str, expression: &str, kind: &str) -> String {
    format!(
        "<XMLPayload><Namespaces>{namespaces}</Namespaces><XPath><Expression>{expression}\
         </Expression>{kind}<Pattern>x</Pattern></XPath></XMLPayload>"
    )
}

fn rejected(body: &str, expected: &str) {
    let config = format!(
        r#"<RegularExpressionProtection name="REP-1">{body}</RegularExpressionProtection>"#
    );
    let refusal = try_policy(&config).err().expect("must be rejected");
    let message = refusal.to_string();
    assert!(message.contains(expected), "{expected}: {message}");
}

#[test]
fn deployment_errors_carry_the_documented_names() {
    let json = |expression: &str| {
        format!(
            "<JSONPayload><JSONPath><Expression>{expression}</Expression>\
             <Pattern>x</Pattern></JSONPath></JSONPayload>"
        )
    };
    rejected("", "NothingToEnforce");
    rejected("<URIPath/>", "NoPatternsToEnforce");
    let unclosed = "<URIPath><Pattern>(unclosed</Pattern></URIPath>";
    rejected(unclosed, "InvalidRegularExpression");
    rejected(&json(""), "EmptyJSONPathExpression");
    rejected(&json("store"), "JSONPathCompilationFailed");
    let unnamed = "<QueryParam><Pattern>x</Pattern></QueryParam>";
    rejected(unnamed, "<QueryParam>");
}

#[test]
fn xml_deployment_errors_carry_the_documented_names() {
    let twice = r#"<Namespace prefix="a">u</Namespace><Namespace prefix="a">v</Namespace>"#;
    let empty = r#"<Namespace prefix="a"></Namespace>"#;
    let nodeset = "<Type>nodeset</Type>";
    rejected(
        &xpath("", "count(//a)", nodeset),
        "CannotBeConvertedToNodeset",
    );
    rejected(&xpath(twice, "/a:b", ""), "DuplicatePrefix");
    rejected(&xpath("", "", ""), "EmptyXPathExpression");
    rejected(&xpath(empty, "/a:b", ""), "NONEmptyPrefixMappedToEmptyURI");
    rejected(&xpath("", "/a[", ""), "XPathCompilationFailed");
    rejected(&xpath("", "/undeclared:a", ""), "XPathCompilationFailed");
    rejected(&xpath("", "/a", "<Type>text</Type>"), "<Type> in <XPath>");
}
