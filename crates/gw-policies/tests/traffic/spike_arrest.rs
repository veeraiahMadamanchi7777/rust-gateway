use crate::common::{fault, fixture_policy, named, run, try_policy, var, World};
use gw_core::Value;
use std::time::Duration;

const VIOLATION: (&str, &str, u16) = (
    "SpikeArrestViolation",
    "policies.ratelimit.SpikeArrestViolation",
    429,
);

#[tokio::test]
async fn smoothing_allows_one_request_per_interval() {
    // 30pm is smoothed to one request every 2 seconds.
    let world = World::new();
    let policy = fixture_policy("spike_arrest/smoothed_30pm.xml");
    let mut ctx = world.get();
    run(&policy, &mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "ratelimit.SA-1.exceed.count"), Value::Int(0));

    world.clock.advance(Duration::from_millis(1900));
    let mut ctx = world.get();
    assert_eq!(named(&fault(&policy, &mut ctx).await), VIOLATION);
    assert_eq!(var(&ctx, "ratelimit.SA-1.exceed.count"), Value::Int(1));
    assert_eq!(var(&ctx, "ratelimit.SA-1.available.count"), Value::Int(0));

    world.clock.advance(Duration::from_millis(200));
    run(&policy, &mut world.get()).await.unwrap();
}

#[tokio::test]
async fn violation_message_names_the_allowed_rate() {
    let world = World::new();
    let policy = fixture_policy("spike_arrest/smoothed_30pm.xml");
    run(&policy, &mut world.get()).await.unwrap();
    let f = policy.execute(&mut world.get()).await.unwrap_err();
    assert_eq!(f.message, "Spike arrest violation. Allowed rate : 30pm");
    assert_eq!(f.policy.as_deref(), Some("SA-1"));
}

#[tokio::test]
async fn effective_count_allows_a_burst_up_to_the_rate() {
    let world = World::new();
    let policy = fixture_policy("spike_arrest/effective_12pm.xml");
    for i in 0..12 {
        let mut ctx = world.get();
        run(&policy, &mut ctx).await.unwrap();
        let left = var(&ctx, "ratelimit.SA-1.available.count");
        assert_eq!(left, Value::Int(11 - i));
    }
    assert_eq!(named(&fault(&policy, &mut world.get()).await), VIOLATION);
}

#[tokio::test]
async fn identifier_groups_requests_per_client() {
    let world = World::new();
    let policy = fixture_policy("spike_arrest/effective_12pm.xml");
    let ctx_for = |client: &str| {
        let mut ctx = world.get();
        ctx.set("client_id", client);
        ctx.request.headers.set("weight", "12");
        ctx
    };
    run(&policy, &mut ctx_for("a")).await.unwrap();
    assert_eq!(named(&fault(&policy, &mut ctx_for("a")).await), VIOLATION);
    run(&policy, &mut ctx_for("b")).await.unwrap();
}

#[tokio::test]
async fn message_weight_must_be_an_integer() {
    let world = World::new();
    let policy = fixture_policy("spike_arrest/effective_12pm.xml");
    let mut ctx = world.get();
    ctx.request.headers.set("weight", "heavy");
    let f = fault(&policy, &mut ctx).await;
    let expected = (
        "InvalidMessageWeight",
        "policies.ratelimit.InvalidMessageWeight",
        500,
    );
    assert_eq!(named(&f), expected);
    assert_eq!(var(&ctx, "ratelimit.SA-1.failed"), Value::Bool(true));
}

#[tokio::test]
async fn rate_is_read_from_a_variable_and_must_resolve() {
    let world = World::new();
    let policy = fixture_policy("spike_arrest/rate_from_header.xml");
    let mut ctx = world.get();
    ctx.request.headers.set("runtime_rate", "1ps");
    run(&policy, &mut ctx).await.unwrap();
    assert_eq!(named(&fault(&policy, &mut ctx).await), VIOLATION);

    let f = fault(&policy, &mut world.get()).await;
    let expected = (
        "FailedToResolveSpikeArrestRate",
        "policies.ratelimit.FailedToResolveSpikeArrestRate",
        500,
    );
    assert_eq!(named(&f), expected);
}

#[test]
fn a_rate_without_ps_or_pm_fails_deployment() {
    let err = try_policy(r#"<SpikeArrest name="SA-1"><Rate>30</Rate></SpikeArrest>"#);
    let message = err.err().expect("must be rejected").to_string();
    assert!(message.contains("InvalidAllowedRate"), "{message}");
}
