//! A counter store the mediation and extension policies never use.

use async_trait::async_trait;
use gw_core::ports::{CounterStore, StoreResult};
use std::time::Duration;

pub struct Unused;

#[async_trait]
impl CounterStore for Unused {
    async fn increment(&self, _: &str, _: u64, _: Duration) -> StoreResult<u64> {
        Ok(0)
    }
    async fn get(&self, _: &str) -> StoreResult<u64> {
        Ok(0)
    }
    async fn reset(&self, _: &str) -> StoreResult<()> {
        Ok(())
    }
}
