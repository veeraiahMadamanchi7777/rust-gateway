use async_trait::async_trait;
use gw_core::ports::{Change, ChangeFeed, ChangeStream, StoreResult};
use tokio::sync::broadcast::{self, error::RecvError};

/// The in-process change feed. The memory and file entity stores publish
/// to it; the Redis feed uses one to hand received changes to a subscriber.
/// Clones share the same feed.
#[derive(Clone)]
pub struct LocalFeed {
    sender: broadcast::Sender<Change>,
}

impl LocalFeed {
    pub const DEFAULT_CAPACITY: usize = 1024;

    /// `capacity` is how many changes a subscriber may leave unread. One
    /// that falls further behind receives `Change::Resync` in place of
    /// the changes it missed.
    pub fn new(capacity: usize) -> Self {
        LocalFeed {
            sender: broadcast::channel(capacity.max(1)).0,
        }
    }

    /// Sends a change to every current subscriber.
    pub fn publish(&self, change: Change) {
        // An error only means nobody is subscribed.
        let _ = self.sender.send(change);
    }

    pub fn stream(&self) -> Box<dyn ChangeStream> {
        Box::new(LocalStream(self.sender.subscribe()))
    }

    /// Completes once every subscriber has gone away.
    pub async fn closed(&self) {
        self.sender.closed().await
    }
}

impl Default for LocalFeed {
    fn default() -> Self {
        LocalFeed::new(Self::DEFAULT_CAPACITY)
    }
}

#[async_trait]
impl ChangeFeed for LocalFeed {
    async fn subscribe(&self) -> StoreResult<Box<dyn ChangeStream>> {
        Ok(self.stream())
    }
}

struct LocalStream(broadcast::Receiver<Change>);

#[async_trait]
impl ChangeStream for LocalStream {
    async fn next(&mut self) -> Option<Change> {
        match self.0.recv().await {
            Ok(change) => Some(change),
            Err(RecvError::Lagged(_)) => Some(Change::Resync),
            Err(RecvError::Closed) => None,
        }
    }
}
