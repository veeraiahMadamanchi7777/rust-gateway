//! What the rate limiting policies keep per gateway instance: the
//! counters of quotas that are not distributed and of smoothing
//! SpikeArrests, the unreported counts of
//! asynchronous ones, and which Quota policies have run (for ResetQuota).

use super::quota::sync::Pending;
use gw_core::Services;
use gw_kit::PerInstance;
use gw_store::memory::MemoryCounterStore;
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
    pub local: MemoryCounterStore,
    pending: Mutex<HashMap<String, Pending>>,
    quotas: Mutex<HashMap<String, QuotaInfo>>,
}

static NODES: PerInstance<Node> = PerInstance::new();

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl Node {
    pub fn of(services: &Services) -> Arc<Node> {
        NODES.of(services, |services| Node {
            local: MemoryCounterStore::new(services.clock.clone()),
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
