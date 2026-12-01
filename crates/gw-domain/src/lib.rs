//! The records two or more crates must agree on: developers, apps, API
//! products, keys, tokens, keystores and their aliases, references,
//! TLS stores and target servers, with the functions that load and find
//! them in the entity store, and the read cache of consumer records.
//! The policies, the runtime, the management API and the control plane
//! all read and write these shapes.

pub mod entities;
pub mod entity_cache;
mod target_server;

pub use target_server::TargetServerRecord;
