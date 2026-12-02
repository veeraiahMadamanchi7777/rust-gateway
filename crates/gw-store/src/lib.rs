//! Adapters behind the storage ports of `gw-core`: memory, file and
//! (with the `redis` feature) Redis. Nothing outside this crate names a
//! concrete store; callers build a [`StoreConfig`] and receive the ports
//! as trait objects in [`Stores`].

mod build;
mod config;
mod escape;
mod expected;
pub mod file;
pub mod memory;
#[cfg(feature = "redis")]
pub mod redis;
mod stores;
mod token_purge;

pub use config::{HotBackend, RecordsBackend, StoreConfig};
pub use stores::{local_state, Stores};
pub use token_purge::DEFAULT_TOKEN_PURGE;
