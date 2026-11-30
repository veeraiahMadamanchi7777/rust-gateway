//! A distributed quota that is not synchronous: the node counts locally
//! and exchanges counts with the central store every sync interval, or
//! sooner after `SyncMessageCount` requests. Between two exchanges it
//! does not see what other nodes counted, so calls over the limit can
//! get through, as the Apigee documentation says.

use super::counting::Request;
use crate::traffic::node::Node;
use gw_core::ports::{Clock, CounterStore, StoreResult};
use gw_kit::{RateWindow, WindowCount};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

/// One counter as this node sees it.
#[derive(Debug, Default)]
pub struct Pending {
    /// The central total at the last exchange.
    pub central: u64,
    /// Counted here since then.
    pub unsynced: u64,
    messages: u64,
    synced_at: Option<SystemTime>,
    expires_at: Option<SystemTime>,
    timer: bool,
}

/// What a node needs to exchange counts for one key.
#[derive(Clone)]
pub struct Exchange {
    pub node: Arc<Node>,
    pub central: Arc<dyn CounterStore>,
    pub clock: Arc<dyn Clock>,
    pub key: String,
    pub window: RateWindow,
    pub interval: Duration,
    pub messages: Option<u64>,
}

impl Exchange {
    fn due(&self, now: SystemTime) -> bool {
        let mut pending = self.node.pending();
        let entry = pending.entry(self.key.clone()).or_default();
        if entry.expires_at.is_some_and(|end| now >= end) {
            *entry = Pending::default();
        }
        let waited = |at: SystemTime| now.duration_since(at).unwrap_or_default();
        let late = entry.synced_at.is_none_or(|at| waited(at) >= self.interval);
        late || self.messages.is_some_and(|m| entry.messages >= m)
    }

    /// Report what was counted here and read the central total.
    async fn flush(&self, now: SystemTime) -> StoreResult<()> {
        let push = self
            .node
            .pending()
            .get_mut(&self.key)
            .map_or(0, |entry| std::mem::take(&mut entry.unsynced));
        let central = &*self.central;
        let counted = match push {
            0 => self.window.peek(central, &self.key, now).await,
            push => self.window.add(central, &self.key, now, push).await,
        };
        let mut pending = self.node.pending();
        let entry = pending.entry(self.key.clone()).or_default();
        let count = counted.inspect_err(|_| entry.unsynced += push)?;
        entry.central = count.used;
        entry.expires_at = Some(count.expires_at);
        entry.synced_at = Some(now);
        entry.messages = 0;
        Ok(())
    }

    /// Count locally; true when a timer should report it later.
    fn count_here(&self, request: &Request) -> (WindowCount, bool) {
        let mut pending = self.node.pending();
        let entry = pending.entry(self.key.clone()).or_default();
        let used = entry.central + entry.unsynced;
        let wanted = used.saturating_add(request.weight);
        if request.weight > 0 {
            entry.messages += 1;
            if request.limit.is_none_or(|limit| wanted <= limit) {
                entry.unsynced += request.weight;
            }
        }
        let start_timer = entry.unsynced > 0 && !entry.timer;
        entry.timer |= start_timer;
        let expires_at = entry.expires_at.unwrap_or(request.now + self.window.length);
        (
            WindowCount {
                used: wanted,
                expires_at,
            },
            start_timer,
        )
    }

    /// Report after one interval even when no further request arrives.
    fn report_later(self) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        runtime.spawn(async move {
            tokio::time::sleep(self.interval).await;
            if let Some(entry) = self.node.pending().get_mut(&self.key) {
                entry.timer = false;
            }
            let _ = self.flush(self.clock.now()).await;
        });
    }

    pub async fn count(self, request: &Request<'_>) -> StoreResult<WindowCount> {
        if self.due(request.now) {
            self.flush(request.now).await?;
        }
        let (count, start_timer) = self.count_here(request);
        if start_timer {
            self.report_later();
        }
        Ok(count)
    }
}
