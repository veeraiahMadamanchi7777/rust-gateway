//! In-memory stand-ins for the ports.

use async_trait::async_trait;
use gw_core::ports::*;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;
use tokio::sync::mpsc;

pub use gw_testkit::FakeEntities as MemStore;

/// Target servers of environment `test` of `acme`.
pub trait TargetServers {
    fn add_target_server(&self, name: &str, body: serde_json::Value);
    fn add_server(&self, name: &str, port: u16);
}

impl TargetServers for MemStore {
    /// Store a target server record for environment `test` of `acme`.
    fn add_target_server(&self, name: &str, body: serde_json::Value) {
        let scope = Scope::Environment("test".to_string());
        let key = EntityKey::new("acme", scope, EntityKind::TargetServer, name);
        self.seed(key, body);
    }

    fn add_server(&self, name: &str, port: u16) {
        let body = serde_json::json!({
            "name": name, "host": "127.0.0.1", "port": port, "isEnabled": true
        });
        self.add_target_server(name, body);
    }
}

pub struct NoCounters;

#[async_trait]
impl CounterStore for NoCounters {
    async fn increment(&self, _: &str, by: u64, _: Duration) -> StoreResult<u64> {
        Ok(by)
    }
    async fn get(&self, _: &str) -> StoreResult<u64> {
        Ok(0)
    }
    async fn reset(&self, _: &str) -> StoreResult<()> {
        Ok(())
    }
}

pub struct NoCache;

#[async_trait]
impl CacheStore for NoCache {
    async fn get(&self, _: &str) -> StoreResult<Option<Vec<u8>>> {
        Ok(None)
    }
    async fn put(&self, _: &str, _: Vec<u8>, _: Duration) -> StoreResult<()> {
        Ok(())
    }
    async fn remove(&self, _: &str) -> StoreResult<()> {
        Ok(())
    }
    async fn remove_prefix(&self, _: &str) -> StoreResult<()> {
        Ok(())
    }
}

pub struct NoTokens;

#[async_trait]
impl TokenStore for NoTokens {
    async fn put(&self, _: &str, _: TokenKind, _: &str, _: TokenEntry) -> StoreResult<()> {
        Ok(())
    }
    async fn get(&self, _: &str, _: TokenKind, _: &str) -> StoreResult<Option<Vec<u8>>> {
        Ok(None)
    }
    async fn delete(&self, _: &str, _: TokenKind, _: &str) -> StoreResult<bool> {
        Ok(false)
    }
    async fn list(&self, _: &str, _: TokenKind, _: TokenFilter<'_>) -> StoreResult<Vec<Vec<u8>>> {
        Ok(Vec::new())
    }
}

/// A change feed the test drives by hand.
pub struct ManualFeed {
    sender: mpsc::UnboundedSender<Change>,
    receiver: Mutex<Option<mpsc::UnboundedReceiver<Change>>>,
}

impl ManualFeed {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();
        ManualFeed {
            sender,
            receiver: Mutex::new(Some(receiver)),
        }
    }

    pub fn publish(&self, change: Change) {
        self.sender.send(change).expect("feed subscriber is gone");
    }
}

struct ManualStream(mpsc::UnboundedReceiver<Change>);

#[async_trait]
impl ChangeStream for ManualStream {
    async fn next(&mut self) -> Option<Change> {
        self.0.recv().await
    }
}

#[async_trait]
impl ChangeFeed for ManualFeed {
    async fn subscribe(&self) -> StoreResult<Box<dyn ChangeStream>> {
        let receiver = self.receiver.lock().unwrap().take();
        let receiver = receiver.ok_or_else(|| StoreError::Unavailable("one subscriber".into()))?;
        Ok(Box::new(ManualStream(receiver)))
    }
}
