use crate::common::{fault, fixture, fixture_policy, named, policy, run, try_policy, var, World};
use gw_core::{MessageContext, Value};

const DENIED: (&str, &str, u16) = ("IPDeniedAccess", "accesscontrol.IPDeniedAccess", 403);

fn forwarded(world: &World, chain: &str) -> MessageContext {
    let mut ctx = world.get();
    ctx.request.headers.set("X-Forwarded-For", chain);
    ctx
}

#[tokio::test]
async fn the_first_matching_rule_decides() {
    let world = World::new();
    let rules = fixture_policy("access_control/rules.xml");
    run(&rules, &mut forwarded(&world, "198.51.100.1"))
        .await
        .unwrap();
    run(&rules, &mut forwarded(&world, "203.0.113.9"))
        .await
        .unwrap(); // no rule: ALLOW

    let mut ctx = forwarded(&world, "198.51.100.77");
    let f = rules.execute(&mut ctx).await.unwrap_err();
    assert_eq!((f.name.as_str(), f.code.as_str(), f.status), DENIED);
    assert_eq!(f.message, "Access Denied for client ip : 198.51.100.77");
    assert_eq!(var(&ctx, "acl.AC-1.failed"), Value::Bool(true));
}

#[tokio::test]
async fn address_and_mask_can_be_message_templates() {
    let world = World::new();
    let rules = fixture_policy("access_control/rules.xml");
    let mut ctx = forwarded(&world, "192.0.2.200");
    ctx.set("blocked.ip", "192.0.2.0");
    ctx.set("blocked.mask", "24");
    assert_eq!(named(&fault(&rules, &mut ctx).await), DENIED);
}

#[tokio::test]
async fn validate_based_on_picks_the_forwarded_addresses_to_check() {
    let world = World::new();
    let chain = "198.51.100.77, 203.0.113.9";
    let based_on = |mode: &str| {
        let extra = format!("<ValidateBasedOn>{mode}</ValidateBasedOn></AccessControl>");
        policy(&fixture("access_control/rules.xml").replace("</AccessControl>", &extra))
    };
    let all = fixture_policy("access_control/rules.xml");
    assert_eq!(
        named(&fault(&all, &mut forwarded(&world, chain)).await),
        DENIED
    );
    let first = based_on("X_FORWARDED_FOR_FIRST_IP");
    assert_eq!(
        named(&fault(&first, &mut forwarded(&world, chain)).await),
        DENIED
    );
    let last = based_on("X_FORWARDED_FOR_LAST_IP");
    run(&last, &mut forwarded(&world, chain)).await.unwrap();
}

#[tokio::test]
async fn an_allow_list_denies_everything_else() {
    let world = World::new();
    let allow_list = fixture_policy("access_control/allow_list.xml");
    let from = |ip: &str| {
        let mut ctx = world.get();
        ctx.set("client.resolved.ip", ip);
        ctx
    };
    run(&allow_list, &mut from("10.11.12.13")).await.unwrap();
    run(&allow_list, &mut from("2001:db8::7")).await.unwrap();
    assert_eq!(
        named(&fault(&allow_list, &mut from("12.31.34.52")).await),
        DENIED
    );
    assert_eq!(
        named(&fault(&allow_list, &mut from("2001:db9::7")).await),
        DENIED
    );
}

#[tokio::test]
async fn an_invalid_address_in_the_client_ip_variable_is_a_fault() {
    let world = World::new();
    let allow_list = fixture_policy("access_control/allow_list.xml");
    let mut ctx = world.get();
    ctx.set("client.resolved.ip", "pwned");
    let f = fault(&allow_list, &mut ctx).await;
    let code = "accesscontrol.InvalidIPAddressInVariable";
    assert_eq!(named(&f), ("InvalidIPAddressInVariable", code, 500));
}

#[tokio::test]
async fn a_non_address_in_the_header_falls_to_the_no_match_action() {
    let world = World::new();
    let rules = fixture_policy("access_control/rules.xml");
    run(&rules, &mut forwarded(&world, "pwned")).await.unwrap();
}

// Apigee: reference/policies/access-control-policy, <IgnoreTrueClientIPHeader>:
// leaving the element out or setting it to false does not lead to Apigee
// evaluating the True-Client-IP header; the address checked is the same.
#[tokio::test]
async fn true_client_ip_is_not_evaluated_whatever_ignore_true_client_ip_header_says() {
    let world = World::new();
    for flag in ["true", "false"] {
        let extra = format!("<IgnoreTrueClientIPHeader>{flag}</IgnoreTrueClientIPHeader>");
        let xml = fixture("access_control/rules.xml")
            .replace("</AccessControl>", &format!("{extra}</AccessControl>"));
        let rules = policy(&xml);
        let mut ctx = forwarded(&world, "203.0.113.9");
        ctx.request.headers.set("True-Client-IP", "198.51.100.77");
        run(&rules, &mut ctx).await.unwrap();
    }
}

#[test]
fn ignore_true_client_ip_header_must_be_a_boolean() {
    let xml = fixture("access_control/rules.xml").replace(
        "</AccessControl>",
        "<IgnoreTrueClientIPHeader>maybe</IgnoreTrueClientIPHeader></AccessControl>",
    );
    assert!(try_policy(&xml).is_err());
}
