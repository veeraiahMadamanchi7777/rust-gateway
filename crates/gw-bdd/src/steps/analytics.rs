//! The analytics records the gateway writes, one per request, after the
//! response has gone to the client; the steps wait for them.

use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::then;
use serde_json::Value;
use std::time::Duration;

async fn records(world: &mut GatewayWorld, at_least: usize) -> Vec<Value> {
    let mut lines = Vec::new();
    for _ in 0..100 {
        lines = world.gw().await.log.lines();
        if lines.len() >= at_least {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let parse = |line: &String| serde_json::from_str(line).expect("a JSON record");
    lines.iter().map(parse).collect()
}

fn shown(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

#[then("one analytics record was written")]
async fn one_record(world: &mut GatewayWorld) {
    let found = records(world, 1).await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(world.gw().await.log.lines().len(), 1);
}

#[then("the analytics record has:")]
async fn record_has(world: &mut GatewayWorld, step: &Step) {
    let wanted = world.pairs(step);
    let found = records(world, 1).await;
    let last = found.last().expect("an analytics record");
    for (field, expected) in wanted {
        let value = last.get(&field).map(shown);
        assert_eq!(
            value.as_deref(),
            Some(expected.as_str()),
            "{field} in {last}"
        );
    }
}

#[then(expr = "the analytics record number {string} is at least {int}")]
async fn number_at_least(world: &mut GatewayWorld, field: String, least: u64) {
    let found = records(world, 1).await;
    let last = found.last().expect("an analytics record");
    let number = last.get(&field).and_then(Value::as_u64);
    assert!(number.is_some_and(|n| n >= least), "{field} in {last}");
}
