use crate::common::{fixture, fixture_policy, policy, run, text, try_policy, var, World};
use gw_core::{Message, MessageContext, Value};

const ORIGIN: &str = "https://www.w3.org";

fn preflight(world: &World, origin: &str, method: &str) -> MessageContext {
    let mut request = Message::request("OPTIONS", "/v1/weather");
    request.headers.set("Origin", origin);
    request.headers.set("Access-Control-Request-Method", method);
    request
        .headers
        .set("Access-Control-Request-Headers", "Content-Type, Accept");
    world.ctx(request)
}

fn cors(ctx: &MessageContext, name: &str) -> Value {
    var(ctx, &format!("cross_origin_resource_sharing.{name}"))
}

#[tokio::test]
async fn an_accepted_preflight_is_answered_by_the_policy() {
    let world = World::new();
    let mut ctx = preflight(&world, ORIGIN, "PUT");
    run(&fixture_policy("cors/add_cors.xml"), &mut ctx)
        .await
        .unwrap();
    let header = |name: &str| ctx.response().headers.get(name).map(str::to_string);
    assert_eq!(ctx.response().status, 200);
    assert_eq!(
        header("Access-Control-Allow-Origin").as_deref(),
        Some(ORIGIN)
    );
    assert_eq!(
        header("Access-Control-Allow-Methods").as_deref(),
        Some("GET, PUT, POST, DELETE")
    );
    let allowed = "origin, x-requested-with, accept, content-type";
    assert_eq!(
        header("Access-Control-Allow-Headers").as_deref(),
        Some(allowed)
    );
    assert_eq!(header("Access-Control-Max-Age").as_deref(), Some("3628800"));
    assert_eq!(
        header("Access-Control-Allow-Credentials").as_deref(),
        Some("true")
    );
    assert_eq!(var(&ctx, gw_core::SKIP_TO_RESPONSE), Value::Bool(true));
    assert_eq!(cors(&ctx, "request.type"), Value::from("PRE_FLIGHT"));
    assert_eq!(cors(&ctx, "preflight.accepted"), Value::Bool(true));
    assert_eq!(cors(&ctx, "request.method"), Value::from("PUT"));
    assert_eq!(cors(&ctx, "allow.origin"), Value::from(ORIGIN));
    assert_eq!(cors(&ctx, "max.age"), Value::Int(3628800));
}

#[tokio::test]
async fn a_preflight_that_is_not_allowed_gets_no_cors_headers() {
    let world = World::new();
    let add_cors = fixture_policy("cors/add_cors.xml");
    let cases = [("https://evil.example", "PUT"), (ORIGIN, "PATCH")];
    for (origin, method) in cases {
        let mut ctx = preflight(&world, origin, method);
        run(&add_cors, &mut ctx).await.unwrap();
        assert_eq!(
            cors(&ctx, "preflight.accepted"),
            Value::Bool(false),
            "{origin} {method}"
        );
        assert_eq!(
            ctx.response().headers.get("Access-Control-Allow-Origin"),
            None
        );
        assert_eq!(var(&ctx, gw_core::SKIP_TO_RESPONSE), Value::Bool(true));
    }
    let mut ctx = preflight(&world, ORIGIN, "PUT");
    ctx.request
        .headers
        .set("Access-Control-Request-Headers", "X-Secret");
    run(&add_cors, &mut ctx).await.unwrap();
    assert_eq!(cors(&ctx, "preflight.accepted"), Value::Bool(false));
}

#[tokio::test]
async fn an_actual_request_gets_its_cors_headers_on_the_response() {
    let world = World::new();
    let add_cors = fixture_policy("cors/add_cors.xml");
    let mut ctx = world.get();
    ctx.set("partner.origin", "https://partner.example");
    ctx.request.headers.set("Origin", "https://partner.example");
    run(&add_cors, &mut ctx).await.unwrap();
    assert_eq!(cors(&ctx, "request.type"), Value::from("ACTUAL"));
    assert_eq!(
        cors(&ctx, "request.origin"),
        Value::from("https://partner.example")
    );
    assert_eq!(var(&ctx, gw_core::SKIP_TO_RESPONSE), Value::Null);

    ctx.set_response(Message::response(200));
    ctx.in_response = true;
    run(&add_cors, &mut ctx).await.unwrap();
    let header = |name: &str| ctx.response().headers.get(name);
    assert_eq!(
        header("Access-Control-Allow-Origin"),
        Some("https://partner.example")
    );
    assert_eq!(
        header("Access-Control-Expose-Headers"),
        Some("X-Request-Id")
    );
    assert_eq!(header("Access-Control-Allow-Credentials"), Some("true"));
}

#[tokio::test]
async fn without_generate_preflight_response_only_variables_are_set() {
    let world = World::new();
    let config = fixture("cors/add_cors.xml").replace(">true</Generate", ">false</Generate");
    let mut ctx = preflight(&world, ORIGIN, "PUT");
    run(&policy(&config), &mut ctx).await.unwrap();
    assert_eq!(cors(&ctx, "preflight.accepted"), Value::Bool(true));
    assert_eq!(
        cors(&ctx, "allow.methods"),
        Value::from("GET, PUT, POST, DELETE")
    );
    assert_eq!(ctx.response().status, 0);
    assert_eq!(var(&ctx, gw_core::SKIP_TO_RESPONSE), Value::Null);
}

#[tokio::test]
async fn a_request_without_an_origin_is_left_alone() {
    let world = World::new();
    let mut ctx = world.get();
    run(&fixture_policy("cors/add_cors.xml"), &mut ctx)
        .await
        .unwrap();
    assert_eq!(
        text(&ctx, "cross_origin_resource_sharing.request.type"),
        None
    );
}

#[tokio::test]
async fn an_unresolved_variable_is_a_fault_unless_ignored() {
    let world = World::new();
    let strict = fixture("cors/add_cors.xml")
        .replace("{partner.origin}", "{wrong.var}")
        .replace(">true</Ignore", ">false</Ignore");
    let mut ctx = preflight(&world, ORIGIN, "PUT");
    let f = policy(&strict).execute(&mut ctx).await.unwrap_err();
    let expected = ("UnresolvedVariable", "steps.cors.UnresolvedVariable", 500);
    assert_eq!((f.name.as_str(), f.code.as_str(), f.status), expected);
    assert_eq!(
        f.message,
        "CORS[AddCORS]: unable to resolve variable wrong.var"
    );
    assert_eq!(var(&ctx, "cors.AddCORS.failed"), Value::Bool(true));
}

#[test]
fn deployment_errors_carry_the_documented_names() {
    let cases = [
        ("<AllowMethods>GET</AllowMethods>", "MissingAllowOrigins"),
        (
            "<AllowOrigins>*</AllowOrigins><MaxAge>soon</MaxAge>",
            "InvalidMaxAge",
        ),
        (
            "<AllowOrigins>*</AllowOrigins><AllowMethods>GET, FETCH</AllowMethods>",
            "InvalidHTTPMethods",
        ),
    ];
    for (body, expected) in cases {
        let config = format!(r#"<CORS name="AddCORS">{body}</CORS>"#);
        let message = try_policy(&config)
            .err()
            .expect("must be rejected")
            .to_string();
        assert!(message.contains(expected), "{expected}: {message}");
    }
}
