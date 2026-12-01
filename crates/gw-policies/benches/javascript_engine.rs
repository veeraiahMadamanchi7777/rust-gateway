//! How much reusing a JavaScript engine saves.
//!
//! `cargo bench -p gw-policies --bench javascript_engine`
//!
//! - warm: one policy run many times on one thread. After the first call
//!   the engine (runtime, object model, compiled script) is reused, which
//!   is what every request after the first pays.
//! - cold: a fresh policy for each run, so each run builds an engine:
//!   what every request paid before engines were kept (a new runtime and
//!   context, the object model and the script evaluated each time).

use gw_core::{Element, Message, MessageContext, Policy, PolicyDef, PolicyRegistry};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SCRIPT: &str = r#"
var user = context.getVariable("request.queryparam.user") || "anonymous";
var sha = crypto.getSHA256();
sha.update(user);
request.headers["X-User-Hash"] = sha.digest();
context.setVariable("greeting", "hello " + user);
"#;

fn policy(registry: &PolicyRegistry) -> Arc<dyn Policy> {
    let mut source = Element::new("Source");
    source.text = SCRIPT.to_string();
    let mut config = Element::new("Javascript");
    config.attrs = vec![
        ("name".into(), "JS-Bench".into()),
        ("timeLimit".into(), "200".into()),
    ];
    config.children = vec![source];
    let def = PolicyDef::from_element(config).expect("a definition");
    registry.build(&def).expect("the policy builds")
}

fn context() -> MessageContext {
    let mut request = Message::request("GET", "/bench");
    request.query.push(("user".into(), "ada".into()));
    MessageContext::new(request)
}

async fn time(runs: u32, mut next: impl FnMut() -> Arc<dyn Policy>) -> Duration {
    let started = Instant::now();
    for _ in 0..runs {
        let policy = next();
        policy
            .execute(&mut context())
            .await
            .expect("the script runs");
    }
    started.elapsed() / runs
}

fn main() {
    let mut registry = PolicyRegistry::default();
    gw_policies::register_all(&mut registry);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("a runtime");
    runtime.block_on(async {
        let warm_policy = policy(&registry);
        time(10, || warm_policy.clone()).await;
        let warm = time(5_000, || warm_policy.clone()).await;
        // Building the policy also checks the script; only the execution
        // is timed here, so the policies are made beforehand.
        let mut fresh: Vec<_> = (0..500).map(|_| policy(&registry)).collect();
        let cold = time(500, || fresh.pop().expect("a policy")).await;
        println!("JavaScript policy, one execution (mean):");
        println!(
            "  engine reused (warm): {:>9.1} µs",
            warm.as_secs_f64() * 1e6
        );
        println!(
            "  engine built  (cold): {:>9.1} µs",
            cold.as_secs_f64() * 1e6
        );
        let ratio = cold.as_secs_f64() / warm.as_secs_f64();
        println!("  reuse is {ratio:.0}x faster");
    });
}
