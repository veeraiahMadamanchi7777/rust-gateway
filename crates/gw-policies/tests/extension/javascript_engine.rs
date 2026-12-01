//! Engines are kept per policy and per thread, and reused safely: what
//! one execution leaves behind is not seen by the next, and an engine
//! goes when its policy does.

use crate::medext_support::{ctx, try_build, var};
use gw_policies::extension::javascript::engines_on_this_thread;

fn policy(name: &str, source: &str) -> std::sync::Arc<dyn gw_core::Policy> {
    let xml = format!(
        "<Javascript name=\"{name}\" timeLimit=\"200\"><Source>{source}</Source></Javascript>"
    );
    try_build(&xml).unwrap_or_else(|e| panic!("{e}"))
}

#[tokio::test]
async fn one_engine_per_policy_is_reused_and_dropped_with_the_policy() {
    let before = engines_on_this_thread();
    let first = policy("JS-A", "context.setVariable('out', 'a');");
    let second = policy("JS-B", "context.setVariable('out', 'b');");
    for _ in 0..5 {
        first.execute(&mut ctx()).await.unwrap();
        second.execute(&mut ctx()).await.unwrap();
    }
    assert_eq!(engines_on_this_thread(), before + 2);
    drop(first);
    // The engine of a dropped policy goes at the next execution here.
    second.execute(&mut ctx()).await.unwrap();
    assert_eq!(engines_on_this_thread(), before + 1);
}

#[tokio::test]
async fn globals_and_session_do_not_pass_from_one_request_to_the_next() {
    let script = "context.setVariable('out', (typeof leaked) + ' ' + context.session.n); \
                  leaked = 1; var declared = 2; context.session.n = 3;";
    let policy = policy("JS-Leak", script);
    for _ in 0..3 {
        let mut ctx = ctx();
        policy.execute(&mut ctx).await.unwrap();
        assert_eq!(var(&ctx, "out").as_deref(), Some("undefined undefined"));
    }
}

#[tokio::test]
async fn an_engine_stopped_by_the_time_limit_is_replaced() {
    let policy = policy(
        "JS-Slow",
        "if (context.getVariable('slow')) { while (true) {} } context.setVariable('out', 'ok');",
    );
    let mut slow = ctx();
    slow.set("slow", true);
    let fault = policy.execute(&mut slow).await.unwrap_err();
    assert!(
        fault.message.contains("exceeded limit of 200ms"),
        "{}",
        fault.message
    );
    let mut quick = ctx();
    policy.execute(&mut quick).await.unwrap();
    assert_eq!(var(&quick, "out").as_deref(), Some("ok"));
}

#[tokio::test]
async fn a_script_error_leaves_the_engine_usable() {
    let policy = policy(
        "JS-Err",
        "if (context.getVariable('fail')) { nothing(); } context.setVariable('out', 'ok');",
    );
    let mut failing = ctx();
    failing.set("fail", true);
    let fault = policy.execute(&mut failing).await.unwrap_err();
    assert_eq!(fault.code, "steps.javascript.ScriptExecutionFailed");
    let mut fine = ctx();
    policy.execute(&mut fine).await.unwrap();
    assert_eq!(var(&fine, "out").as_deref(), Some("ok"));
}
