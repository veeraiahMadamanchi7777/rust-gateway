//! The gateway's wiring as a library, so the binary and the end-to-end
//! tests start exactly the same thing.

pub mod apply;
pub mod bootstrap;
pub mod client;
pub mod config;
pub mod convert;
pub mod deploy;
pub mod entity_feed;
pub mod instance;
pub mod kvm_feed;
pub mod migrate;
pub mod observability;
mod package;
pub mod policy_ports;
pub mod progress;
mod safety_net;
pub mod validate;
pub mod wiring;

pub use config::GatewayConfig;
pub use instance::Instance;
pub use observability::Observability;
pub use wiring::Wiring;
