//! What the rate limiting policies keep per gateway instance: the
//! counters of quotas that are not distributed and of smoothing
//! SpikeArrests, the unreported counts of
//! asynchronous ones, and which Quota policies have run (for ResetQuota).
//! It lives in the instance's `LocalState`, so it outlives snapshots.

use super::quota::sync::Pending;
use gw_core::ports::CounterStore;
use gw_core::Services;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

/// What ResetQuota must know about a Quota policy to find its counter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuotaInfo {
    /// `<SharedName>` or the policy name.
    pub counter: String,
    /// `stepName` of `<UseQuotaConfigInAPIProduct>`.
    pub product_step: Option<String>,
}

pub struct Node {
    /// Counters no other instance sees, whatever store is configured.
    pub local: Arc<dyn CounterStore>,
    pending: Mutex<HashMap<String, Pending>>,
    quotas: Mutex<HashMap<String, QuotaInfo>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl Node {
    pub fn of(services: &Services) -> Arc<Node> {
        let local = &services.local;
        local.get(|| Node {
            local: local.counters().clone(),
            pending: Mutex::default(),
            quotas: Mutex::default(),
        })
    }

    pub fn pending(&self) -> MutexGuard<'_, HashMap<String, Pending>> {
        lock(&self.pending)
    }

    /// Remember a Quota policy of the proxy `scope` names.
    pub fn register(&self, scope: &str, policy: &str, info: QuotaInfo) {
        lock(&self.quotas).insert(format!("{scope}|{policy}"), info);
    }

    pub fn quota(&self, scope: &str, policy: &str) -> Option<QuotaInfo> {
        lock(&self.quotas)
            .get(&format!("{scope}|{policy}"))
            .cloned()
    }
}
