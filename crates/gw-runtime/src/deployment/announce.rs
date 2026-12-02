//! Telling newly built policies that their deployment goes into service
//! (`Policy::deployed`), once, before it takes traffic.

use super::Deployment;
use gw_core::{Deployed, Policy};
use std::sync::{Arc, Mutex};

/// A policy built for a deployment, with the proxy and revision it
/// belongs to (`None` in a shared flow).
pub(crate) struct FreshPolicy {
    pub proxy: Option<(String, String)>,
    pub policy: Arc<dyn Policy>,
}

/// The policies of an environment still to be told; taken once.
#[derive(Default)]
pub struct Fresh(Mutex<Vec<FreshPolicy>>);

impl Fresh {
    pub(crate) fn new(policies: Vec<FreshPolicy>) -> Self {
        Fresh(Mutex::new(policies))
    }

    fn take(&self) -> Vec<FreshPolicy> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

impl Deployment {
    /// Call `Policy::deployed` on every policy built for this deployment
    /// and not yet told. A policy kept from the previous snapshot was
    /// told then. A failure is logged; the policy may retry when it runs.
    pub async fn announce(&self) {
        for env in self.environments.values() {
            for fresh in env.fresh.take() {
                let proxy = fresh.proxy.as_ref().map(|(p, r)| (p.as_str(), r.as_str()));
                let at = Deployed {
                    services: &env.services,
                    proxy,
                };
                if let Err(reason) = fresh.policy.deployed(&at).await {
                    eprintln!(
                        "environment {}: a deployment step failed: {reason}",
                        env.name
                    );
                }
            }
        }
    }
}
