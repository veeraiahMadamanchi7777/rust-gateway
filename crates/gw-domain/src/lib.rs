//! The records two or more crates must agree on: developers, apps, API
//! products, keys, tokens, keystores and their aliases, references,
//! TLS stores and target servers, with the functions that load and find
//! them in the entity store, and the read caches of consumer records and
//! key value maps.
//! Also `SslInfo`, the TLS settings of a target endpoint, a target server
//! or a ServiceCallout, resolved against those stores.
//! The policies, the runtime, the management API and the control plane
//! all read and write these shapes.

pub mod entities;
pub mod entity_cache;
pub mod kvm_cache;
mod ssl_info;
mod target_server;

pub use ssl_info::SslInfo;
pub use target_server::TargetServerRecord;
