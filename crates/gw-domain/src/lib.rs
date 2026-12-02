//! The records two or more crates must agree on: developers, apps, API
//! products, keys, tokens, keystores and their aliases, references,
//! TLS stores and target servers, with the functions that load and find
//! them in the entity store, and the read caches of consumer records and
//! key value maps.
//! Also `SslInfo`, the TLS settings of a target endpoint, a target server
//! or a ServiceCallout, resolved against those stores, and [`balancer`], the
//! load-balancing algorithms both share, and [`sigv4`], AWS Signature
//! Version 4 for the calls of either.
//! The control plane's records (environments, groups, bundles, revisions,
//! deployments, flow hooks) are in [`records`].
//! The policies, the runtime, the management API and the control plane
//! all read and write these shapes.

pub mod balancer;
pub mod entities;
pub mod entity_cache;
pub mod kvm_cache;
pub mod kvm_record;
pub mod records;
pub mod repo;
pub mod sigv4;
mod ssl_info;
mod target_server;

pub use ssl_info::SslInfo;
pub use target_server::TargetServer;
