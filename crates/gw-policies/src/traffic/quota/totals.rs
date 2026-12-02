//! `class.total.exceed.count`: the requests a class rejected, summed over
//! every quota interval. Kept in a counter next to the quota's, in the
//! same store, that no interval resets.
//! Apigee: reference/policies/quota-policy#variables.

use super::distribution::Distribution;
use crate::traffic::node::Node;
use gw_core::ports::{CounterStore, StoreResult};
use gw_core::Services;
use std::sync::Arc;
use std::time::Duration;

/// Long enough to outlast any interval: about a hundred years.
const FOREVER: Duration = Duration::from_secs(100 * 365 * 86_400);

/// Count one more rejection when `exceeded`, and return the total.
pub async fn class_total(
    distribution: Distribution,
    services: &Arc<Services>,
    key: &str,
    exceeded: bool,
) -> StoreResult<u64> {
    let node = Node::of(services);
    let counters: &dyn CounterStore = match distribution {
        Distribution::Local => &*node.local,
        _ => &*services.counters,
    };
    let key = format!("{key}|total.exceed");
    match exceeded {
        true => counters.increment(&key, 1, FOREVER).await,
        false => counters.get(&key).await,
    }
}
