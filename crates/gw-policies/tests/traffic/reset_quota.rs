use crate::common::{fault, fixture_policy, named, run, try_policy, var, World};
use gw_core::Value;

#[tokio::test]
async fn gives_back_the_allowed_amount_to_the_named_quota() {
    let world = World::new();
    let quota = fixture_policy("quota/flexi.xml"); // 3 per minute
    let reset = fixture_policy("reset_quota/by_two.xml");
    for _ in 0..3 {
        run(&quota, &mut world.get()).await.unwrap();
    }
    assert!(quota.execute(&mut world.get()).await.is_err());

    run(&reset, &mut world.get()).await.unwrap();
    let mut ctx = world.get();
    run(&quota, &mut ctx).await.unwrap();
    // The rejected call was not counted: 3 used, 2 given back, 1 more used.
    assert_eq!(var(&ctx, "ratelimit.Q-1.used.count"), Value::Int(2));
    run(&quota, &mut world.get()).await.unwrap();
    assert!(quota.execute(&mut world.get()).await.is_err());
}

#[tokio::test]
async fn quota_identifier_class_and_amount_can_come_from_variables() {
    let world = World::new();
    let quota = fixture_policy("quota/class.xml"); // silver: 1 per day
    let reset = fixture_policy("reset_quota/dynamic.xml");
    let silver = || {
        let mut ctx = world.get();
        ctx.request.headers.set("developer_segment", "silver");
        ctx
    };
    run(&quota, &mut silver()).await.unwrap();
    assert!(quota.execute(&mut silver()).await.is_err());

    let mut ctx = world.get();
    for (name, value) in [
        ("quotapolicy", "Q-1"),
        ("class", "silver"),
        ("allowquota", "5"),
    ] {
        ctx.request.headers.set(name, value);
    }
    run(&reset, &mut ctx).await.unwrap();
    run(&quota, &mut silver()).await.unwrap();
}

#[tokio::test]
async fn unresolved_references_raise_the_documented_faults() {
    let world = World::new();
    let reset = fixture_policy("reset_quota/dynamic.xml");
    let mut ctx = world.get();
    let f = fault(&reset, &mut ctx).await;
    let code = "policies.resetquota.FailedToResolveRLPolicy";
    assert_eq!(named(&f), ("FailedToResolveRLPolicy", code, 500));

    ctx.request.headers.set("quotapolicy", "Q-1");
    let f = fault(&reset, &mut ctx).await;
    let code = "policies.resetquota.FailedToResolveAllowCountRef";
    assert_eq!(named(&f), ("FailedToResolveAllowCountRef", code, 500));
}

#[test]
fn a_count_that_is_not_an_integer_fails_deployment() {
    let config = r#"<ResetQuota name="RQ-1"><Quota name="Q-1">
        <Identifier name="_default"><Allow>lots</Allow></Identifier></Quota></ResetQuota>"#;
    let message = try_policy(config)
        .err()
        .expect("must be rejected")
        .to_string();
    assert!(message.contains("InvalidCount"), "{message}");
}
