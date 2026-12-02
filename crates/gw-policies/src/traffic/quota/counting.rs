//! Counts one request in the store the quota's distribution names.

use super::distribution::Distribution;
use super::sync::Exchange;
use crate::traffic::node::Node;
use gw_core::ports::{CounterStore, StoreResult};
use gw_core::Services;
use gw_kit::{RateWindow, WindowCount};
use std::sync::Arc;
use std::time::SystemTime;

pub struct Request<'a> {
    pub key: &'a str,
    pub window: RateWindow,
    pub now: SystemTime,
    /// Zero only reads the count.
    pub weight: u64,
    /// The limit a counted request must stay within, when one is enforced.
    pub limit: Option<u64>,
}

async fn direct(counters: &dyn CounterStore, request: &Request<'_>) -> StoreResult<WindowCount> {
    let (window, key, now) = (request.window, request.key, request.now);
    match request.weight {
        0 => window.peek(counters, key, now).await,
        weight => {
            window
                .add_within(counters, key, now, weight, request.limit)
                .await
        }
    }
}

pub async fn count(
    distribution: Distribution,
    services: &Arc<Services>,
    request: &Request<'_>,
) -> StoreResult<WindowCount> {
    let node = Node::of(services);
    match distribution {
        Distribution::Local => direct(&*node.local, request).await,
        Distribution::Synchronous => direct(&*services.counters, request).await,
        Distribution::Asynchronous { interval, messages } => {
            let exchange = Exchange {
                node,
                central: services.counters.clone(),
                clock: services.clock.clone(),
                key: request.key.to_string(),
                window: request.window,
                interval,
                messages,
            };
            exchange.count(request).await
        }
    }
}
