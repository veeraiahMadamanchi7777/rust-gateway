//! Ports: the traits through which the runtime, the policies and the
//! management API reach state. Adapters (memory, file, Redis) implement
//! them in `gw-store`; nothing outside that crate names a concrete store.
//!
//! Two groups, because they scale differently:
//! - records that every instance must agree on ([`EntityStore`],
//!   [`BlobStore`], and [`ChangeFeed`] to hear about changes), and
//! - hot per-request state ([`CounterStore`], [`CacheStore`], and the
//!   OAuth tokens in [`TokenStore`]).

mod blob_store;
mod cache_store;
mod change_feed;
mod clock;
mod counter_store;
mod entity;
mod entity_store;
mod error;
mod flow_invoker;
mod http_client;
mod http_exchange;
mod token_store;
mod window_log;

pub use blob_store::BlobStore;
pub use cache_store::CacheStore;
pub use change_feed::{Change, ChangeFeed, ChangeStream};
pub use clock::{Clock, SystemClock};
pub use counter_store::CounterStore;
pub use entity::{EntityKey, EntityKind, Feeds, Record, Scope};
pub use entity_store::{EntityStore, Expected};
pub use error::{StoreError, StoreResult};
pub use flow_invoker::{FlowInvoker, LocalProxy};
pub use http_client::{HttpClient, HttpError, OutboundRequest};
pub use http_exchange::{
    read_all, Answer, BodyReader, BodyStream, ConnectOptions, Exchange, TlsOptions,
};
pub use token_store::{TokenEntry, TokenFilter, TokenKind, TokenStore};
pub use window_log::{WindowAdd, WindowTotal};
