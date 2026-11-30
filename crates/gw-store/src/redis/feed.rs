use super::{unavailable, wire};
use crate::memory::LocalFeed;
use async_trait::async_trait;
use futures_util::StreamExt;
use gw_core::ports::{Change, ChangeFeed, ChangeStream, StoreResult};
use redis::aio::{PubSubSink, PubSubStream};
use std::time::Duration;

const PING_EVERY: Duration = Duration::from_secs(5);
const FIRST_RETRY: Duration = Duration::from_millis(100);
const SLOWEST_RETRY: Duration = Duration::from_secs(5);

/// Changes over Redis pub/sub. Each subscriber gets its own connection
/// and a pump task that moves messages into a bounded in-process feed.
/// The subscriber receives `Change::Resync` after the connection was lost
/// and re-made, and when it leaves more than `capacity` changes unread.
pub struct RedisChangeFeed {
    client: redis::Client,
    channel: String,
    capacity: usize,
}

impl RedisChangeFeed {
    pub(crate) fn new(client: redis::Client, channel: String, capacity: usize) -> Self {
        RedisChangeFeed {
            client,
            channel,
            capacity,
        }
    }
}

#[async_trait]
impl ChangeFeed for RedisChangeFeed {
    /// Returns once Redis has confirmed the subscription, so no change
    /// made after this call is missed.
    async fn subscribe(&self) -> StoreResult<Box<dyn ChangeStream>> {
        let link = open(&self.client, &self.channel)
            .await
            .map_err(unavailable)?;
        let local = LocalFeed::new(self.capacity);
        let stream = local.stream();
        let pump = Pump {
            client: self.client.clone(),
            channel: self.channel.clone(),
            local,
        };
        tokio::spawn(pump.run(link));
        Ok(stream)
    }
}

type Link = (PubSubSink, PubSubStream);

async fn open(client: &redis::Client, channel: &str) -> redis::RedisResult<Link> {
    let mut pubsub = client.get_async_pubsub().await?;
    pubsub.subscribe(channel).await?;
    Ok(pubsub.split())
}

struct Pump {
    client: redis::Client,
    channel: String,
    local: LocalFeed,
}

impl Pump {
    /// Runs until the subscriber drops its stream.
    async fn run(self, mut link: Link) {
        loop {
            tokio::select! {
                _ = self.local.closed() => return,
                _ = self.forward(&mut link) => {}
            }
            // The connection is gone. Whatever was published until the
            // new one is subscribed is lost, so the subscriber must reload.
            tokio::select! {
                _ = self.local.closed() => return,
                fresh = self.reopen() => link = fresh,
            }
            self.local.publish(Change::Resync);
        }
    }

    /// Passes messages on until the connection fails. A ping at quiet
    /// times finds a connection that died without closing.
    async fn forward(&self, (sink, stream): &mut Link) {
        loop {
            match tokio::time::timeout(PING_EVERY, stream.next()).await {
                Ok(Some(message)) => self
                    .local
                    .publish(wire::decode(message.get_payload_bytes())),
                Ok(None) => return,
                Err(_quiet) => {
                    let ping = tokio::time::timeout(PING_EVERY, sink.ping::<String>()).await;
                    if !matches!(ping, Ok(Ok(_))) {
                        return;
                    }
                }
            }
        }
    }

    async fn reopen(&self) -> Link {
        let mut wait = FIRST_RETRY;
        loop {
            if let Ok(link) = open(&self.client, &self.channel).await {
                return link;
            }
            tokio::time::sleep(wait).await;
            wait = (wait * 2).min(SLOWEST_RETRY);
        }
    }
}
