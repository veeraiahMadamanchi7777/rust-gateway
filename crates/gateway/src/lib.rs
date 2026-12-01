//! The gateway's wiring as a library, so the binary and the end-to-end
//! tests start exactly the same thing.

pub mod apply;
pub mod bootstrap;
pub mod client;
pub mod config;
pub mod deploy;
pub mod instance;
pub mod migrate;
pub mod observability;
pub mod progress;
pub mod wiring;

pub use config::GatewayConfig;
pub use instance::Instance;
pub use observability::Observability;
pub use wiring::Wiring;
