//! How far an instance has followed the change feed: the changes
//! published against the changes it has finished applying. Tests use it
//! to wait until a management call is in service instead of sleeping.

use gw_core::ports::ChangeStream;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinHandle;

#[derive(Clone, Default)]
pub struct FeedProgress {
    published: Arc<AtomicU64>,
    applied: Arc<AtomicU64>,
}

impl FeedProgress {
    pub fn new(applied: Arc<AtomicU64>) -> Self {
        FeedProgress {
            published: Arc::default(),
            applied,
        }
    }

    /// Count every change on `changes` as published.
    pub fn count(&self, mut changes: Box<dyn ChangeStream>) -> JoinHandle<()> {
        let published = self.published.clone();
        tokio::spawn(async move {
            while changes.next().await.is_some() {
                published.fetch_add(1, Ordering::SeqCst);
            }
        })
    }

    /// How many changes the feed has announced so far.
    pub fn published(&self) -> u64 {
        self.published.load(Ordering::SeqCst)
    }

    fn caught_up(&self, level: u64) -> bool {
        self.published.load(Ordering::SeqCst) == level
            && self.applied.load(Ordering::SeqCst) >= level
    }

    /// Return once every change published so far has been applied and no
    /// new one has arrived for two short checks in a row.
    pub async fn settle(&self) {
        let mut calm = 0;
        while calm < 2 {
            let level = self.published.load(Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(5)).await;
            calm = if self.caught_up(level) { calm + 1 } else { 0 };
        }
    }
}
