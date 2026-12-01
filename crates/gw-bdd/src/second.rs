//! A second gateway on the scenario's data directory. It has its own
//! stores, so to the first it is another process writing the same files.

use crate::harness::{config, target, Running};
use gateway::client::MgmtClient;
use gateway::{Instance, Wiring};
use gw_store::StoreConfig;
use std::time::Duration;

pub struct Second {
    pub instance: Instance,
    pub mgmt: MgmtClient,
}

impl Second {
    pub async fn start(first: &Running) -> Second {
        let wiring = Wiring {
            clock: first.clock.clone(),
            http: first.route.clone(),
        };
        let started = Instance::start_with(
            &config(StoreConfig::file(first.dir.path().join("data"))),
            wiring,
        )
        .await;
        let instance = started.expect("the second gateway starts");
        let mgmt = MgmtClient::new(&target(&instance));
        Second { instance, mgmt }
    }
}

impl Running {
    /// Wait until this gateway has heard of a change made after
    /// `before` changes were announced, and serves it.
    pub async fn hears_change(&self, before: u64) {
        for _ in 0..1000 {
            if self.instance.progress.published() > before {
                return self.instance.progress.settle().await;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("the change made by the second process was never announced");
    }
}
