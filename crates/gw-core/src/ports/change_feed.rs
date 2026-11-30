use super::{EntityKey, StoreResult};
use async_trait::async_trait;

/// One change to the entity store.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Put {
        key: EntityKey,
        version: u64,
    },
    Delete {
        key: EntityKey,
    },
    /// The subscriber may have missed changes (a reconnect, or it fell
    /// behind). It must reload everything it holds.
    Resync,
}

/// How a gateway instance hears that another instance changed something:
/// a deploy, a new API key, a revoked app. Every instance subscribes and
/// rebuilds the affected part of its in-memory snapshot.
#[async_trait]
pub trait ChangeFeed: Send + Sync {
    async fn subscribe(&self) -> StoreResult<Box<dyn ChangeStream>>;
}

#[async_trait]
pub trait ChangeStream: Send {
    /// The next change, or `None` when the feed has closed.
    async fn next(&mut self) -> Option<Change>;
}
