use crate::common::fakes::START_SECS;
use crate::common::{fault, fixture_policy, named, run, text, var, World};
use gw_core::{MessageContext, Policy, Value};
use std::sync::Arc;
use std::time::Duration;

const VIOLATION: (&str, &str, u16) = ("QuotaViolation", "policies.ratelimit.QuotaViolation", 429);

async fn allowed(policy: &Arc<dyn Policy>, mut ctx: MessageContext) -> MessageContext {
    run(policy, &mut ctx).await.unwrap();
    ctx
}

async fn rejected(policy: &Arc<dyn Policy>, mut ctx: MessageContext) -> MessageContext {
    assert_eq!(named(&fault(policy, &mut ctx).await), VIOLATION);
    ctx
}

#[tokio::test]
async fn flexi_counts_from_the_first_request_and_sets_the_documented_variables() {
    let world = World::new();
    let policy = fixture_policy("quota/flexi.xml");
    world.clock.advance(Duration::from_secs(10));
    let ctx = allowed(&policy, world.get()).await;
    assert_eq!(var(&ctx, "ratelimit.Q-1.allowed.count"), Value::Int(3));
    assert_eq!(var(&ctx, "ratelimit.Q-1.used.count"), Value::Int(1));
    assert_eq!(var(&ctx, "ratelimit.Q-1.available.count"), Value::Int(2));
    assert_eq!(var(&ctx, "ratelimit.Q-1.exceed.count"), Value::Int(0));
    assert_eq!(
        text(&ctx, "ratelimit.Q-1.identifier").as_deref(),
        Some("_default")
    );
    let expiry = (START_SECS + 70) as i64 * 1000;
    assert_eq!(var(&ctx, "ratelimit.Q-1.expiry.time"), Value::Int(expiry));

    allowed(&policy, world.get()).await;
    allowed(&policy, world.get()).await;
    let ctx = rejected(&policy, world.get()).await;
    assert_eq!(var(&ctx, "ratelimit.Q-1.exceed.count"), Value::Int(1));
    assert_eq!(var(&ctx, "ratelimit.Q-1.available.count"), Value::Int(0));

    world.clock.advance(Duration::from_secs(61));
    allowed(&policy, world.get()).await;
}

#[tokio::test]
async fn violation_message_names_the_identifier() {
    let world = World::new();
    let policy = fixture_policy("quota/class.xml");
    let mut ctx = world.get();
    ctx.request.headers.set("developer_segment", "silver");
    run(&policy, &mut ctx).await.unwrap();
    let f = policy.execute(&mut ctx).await.unwrap_err();
    let expected = "Rate limit quota violation. Quota limit  exceeded. Identifier : _default";
    assert_eq!(f.message, expected);
}

#[tokio::test]
async fn identifier_keeps_one_counter_per_client_and_weight_counts_more() {
    let world = World::new();
    let policy = fixture_policy("quota/flexi.xml");
    let ctx_for = |client: &str, weight: &str| {
        let mut ctx = world.get();
        ctx.set("client_id", client);
        ctx.request.headers.set("weight", weight);
        ctx
    };
    let ctx = allowed(&policy, ctx_for("a", "3")).await;
    assert_eq!(var(&ctx, "ratelimit.Q-1.used.count"), Value::Int(3));
    assert_eq!(text(&ctx, "ratelimit.Q-1.identifier").as_deref(), Some("a"));
    rejected(&policy, ctx_for("a", "1")).await;
    allowed(&policy, ctx_for("b", "1")).await;

    let mut ctx = ctx_for("b", "many");
    let f = fault(&policy, &mut ctx).await;
    let expected = (
        "InvalidMessageWeight",
        "policies.ratelimit.InvalidMessageWeight",
        500,
    );
    assert_eq!(named(&f), expected);
    assert_eq!(var(&ctx, "ratelimit.Q-1.failed"), Value::Bool(true));
}

#[tokio::test]
async fn calendar_resets_at_intervals_from_the_start_time() {
    // Started 23:30; the clock is at 00:00, so the window ends at 00:30.
    let world = World::new();
    let policy = fixture_policy("quota/calendar.xml");
    let ctx = allowed(&policy, world.get()).await;
    let expiry = (START_SECS + 1800) as i64 * 1000;
    assert_eq!(var(&ctx, "ratelimit.Q-1.expiry.time"), Value::Int(expiry));
    allowed(&policy, world.get()).await;
    rejected(&policy, world.get()).await;
    world.clock.advance(Duration::from_secs(1801));
    allowed(&policy, world.get()).await;
}

#[tokio::test]
async fn without_a_type_the_window_starts_at_the_beginning_of_the_unit() {
    let world = World::new();
    let policy = fixture_policy("quota/default_type.xml");
    world.clock.advance(Duration::from_secs(45));
    allowed(&policy, world.get()).await;
    allowed(&policy, world.get()).await;
    rejected(&policy, world.get()).await;
    world.clock.advance(Duration::from_secs(15)); // the next minute begins
    allowed(&policy, world.get()).await;
}

#[tokio::test]
async fn rolling_window_looks_back_over_the_interval() {
    let world = World::new();
    let policy = fixture_policy("quota/rolling.xml");
    for _ in 0..4 {
        allowed(&policy, world.get()).await;
    }
    rejected(&policy, world.get()).await;
    world.clock.advance(Duration::from_secs(30));
    rejected(&policy, world.get()).await;
    world.clock.advance(Duration::from_secs(91));
    allowed(&policy, world.get()).await;
}

#[tokio::test]
async fn class_selects_the_limit_and_an_unknown_class_is_a_violation() {
    let world = World::new();
    let policy = fixture_policy("quota/class.xml");
    let ctx_for = |segment: &str| {
        let mut ctx = world.get();
        ctx.request.headers.set("developer_segment", segment);
        ctx
    };
    let ctx = allowed(&policy, ctx_for("platinum")).await;
    assert_eq!(
        text(&ctx, "ratelimit.Q-1.class").as_deref(),
        Some("platinum")
    );
    assert_eq!(
        var(&ctx, "ratelimit.Q-1.class.allowed.count"),
        Value::Int(2)
    );
    assert_eq!(var(&ctx, "ratelimit.Q-1.class.used.count"), Value::Int(1));
    allowed(&policy, ctx_for("silver")).await;
    rejected(&policy, ctx_for("silver")).await;
    allowed(&policy, ctx_for("platinum")).await;
    rejected(&policy, ctx_for("bronze")).await;
}

#[tokio::test]
async fn settings_come_from_variables_and_must_resolve() {
    let world = World::new();
    let policy = fixture_policy("quota/dynamic.xml");
    let mut ctx = world.get();
    let f = fault(&policy, &mut ctx).await;
    let code = "policies.ratelimit.FailedToResolveQuotaIntervalReference";
    assert_eq!(
        named(&f),
        ("FailedToResolveQuotaIntervalReference", code, 500)
    );

    ctx.set("plan.interval", "2");
    let f = fault(&policy, &mut ctx).await;
    let code = "policies.ratelimit.FailedToResolveQuotaIntervalTimeUnitReference";
    let name = "FailedToResolveQuotaIntervalTimeUnitReference";
    assert_eq!(named(&f), (name, code, 500));

    ctx.set("plan.timeunit", "hour");
    run(&policy, &mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "ratelimit.Q-1.allowed.count"), Value::Int(5));
    let expiry = (START_SECS + 7200) as i64 * 1000;
    assert_eq!(var(&ctx, "ratelimit.Q-1.expiry.time"), Value::Int(expiry));
    ctx.set("plan.limit", 1i64);
    rejected(&policy, ctx).await;
}

#[tokio::test]
async fn shared_counter_is_enforced_in_one_policy_and_counted_in_another() {
    let world = World::new();
    let enforce = fixture_policy("quota/shared_enforce.xml");
    let count = fixture_policy("quota/shared_count.xml");
    let ctx = allowed(&enforce, world.get()).await;
    assert_eq!(var(&ctx, "ratelimit.Q-Enforce.used.count"), Value::Int(0));

    let mut ctx = world.get();
    ctx.set("total_tokens", 150i64);
    let ctx = allowed(&count, ctx).await; // counts past the limit without a fault
    assert_eq!(var(&ctx, "ratelimit.Q-Count.used.count"), Value::Int(150));
    rejected(&enforce, world.get()).await;
}
